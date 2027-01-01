package io.cortexkit.alfonso.words

import java.math.BigDecimal
import java.math.BigInteger
import java.text.Bidi
import java.text.NumberFormat
import java.util.IllformedLocaleException
import java.util.Locale

/**
 * A sentence of the app that isn't a text yet: which one it is, and what goes into it. Two that say the same are equal, so a
 * screen can compare them without making a text.
 *
 * A screen gets the text with [Texts.write].
 *
 * @property resource a string in `strings.xml`, or a plural if there is a [count].
 * @property count what decides between the forms of a plural. It's the first thing that goes into the sentence, before [with].
 * @property with what goes into the sentence, in the order of its places.
 */
data class Sentence(val resource: Int, val count: Long?, val with: List<Filling>)

/** What can go into a sentence. */
sealed interface Filling {
    /**
     * What somebody or something is called: a Fonso, a computer, an address. It stands in a sentence as it is. [nameOf] makes one
     * and takes out what a name must not have.
     */
    @ConsistentCopyVisibility
    data class Name private constructor(
        val text: String,
        internal val mark: String?,
        internal val unnamed: Unnamed?,
    ) : Filling {
        internal constructor(text: String, mark: String? = null) : this(text, mark, null)
        internal constructor(kind: Unnamed, mark: String? = null) : this("", mark, kind)

        internal enum class Unnamed(val resource: Int) {
            Computer(R.string.hire_unnamed_computer),
            Fonso(R.string.unnamed_fonso),
            Room(R.string.unnamed_room),
            Program(R.string.unnamed_program),
            Project(R.string.unnamed_project),
            Workspace(R.string.unnamed_workspace),
            Provider(R.string.unnamed_provider),
            Persona(R.string.unnamed_persona),
            Model(R.string.unnamed_model),
            Service(R.string.unnamed_service),
            Person(R.string.room_someone),
            UnknownFonso(R.string.perm_unknown_fonso),
        }
    }

    /**
     * What a Fonso, a program or the person has written. **The sentence has to have quotation marks around it,** so that nobody
     * takes it for something that the app says. A test looks at every sentence that has one.
     */
    @ConsistentCopyVisibility
    data class Quoted internal constructor(val text: String) : Filling

    /** A complete sentence supplied by the computer. It stands on its own, without quotation marks. */
    @ConsistentCopyVisibility
    data class Reported internal constructor(val text: String) : Filling

    /**
     * Somebody else's own words that can't be taken for something that the app says, so they need no quotation marks. Only [plainOrMarked] and
     * [plainAddressOrMarked] make one of a text that comes from elsewhere.
     */
    @ConsistentCopyVisibility
    data class Plain internal constructor(val text: String) : Filling

    /** A folder shown as an address, not quoted as part of the surrounding sentence. */
    @ConsistentCopyVisibility
    data class Folder internal constructor(val text: String) : Filling

    /** A whole number. */
    data class Number(val number: Long) : Filling

    /** A whole number in the language of the phone, including the full range of unsigned values. */
    data class LocalNumber(val number: ULong) : Filling

    /** Already written by the app's language table; spaces and punctuation are part of the text. */
    data class Exact(val text: String) : Filling

    /** A number that can have decimals. The person's language decides how it's written. */
    data class Decimal(val number: Double) : Filling

    /**
     * An amount of money or of credit, with exactly as many digits behind the point as it has, and a mark between the thousands. The
     * person's language decides how it's written.
     */
    data class Amount(val amount: BigDecimal) : Filling

    /** Several of these, one directly behind the other, such as the name of a flow with a moment in it. The spaces are in the pieces. */
    data class Pieces(val pieces: List<Filling>) : Filling

    /** A list whose conjunction belongs to the language of the sentence. */
    data class Listed internal constructor(val items: List<Filling>, val alternatives: Boolean) : Filling

    /** A moment or a day, written by a [Clock] already. */
    data class Time(val text: String) : Filling

    /** A duration in one or two units, independent of the words around it. */
    data class Span internal constructor(val sentence: Sentence) : Filling

    /** A relative time whose English may already be supplied by the system. */
    data class Relative internal constructor(
        val fallback: Sentence,
        val count: Long,
        val unit: RelativeUnit,
        val upcoming: Boolean,
        val style: RelativeStyle,
    ) : Filling

    /** A language named by its tag, to be written in the language of the sentence. */
    data class Language(val tag: String?, val fallback: Sentence) : Filling

    /** Some words of the app itself. */
    data class Words(val sentence: Sentence) : Filling
}

/** What a page shows at a place where either somebody's own words or a sentence of the app can stand. The two never look the same. */
sealed interface Line {
    /** Written by a Fonso, a program or the person, and shown as it is, in the look of such words. */
    data class Own(val text: String) : Line

    /** Said by the app. */
    data class Ours(val sentence: Sentence) : Line
}

/**
 * A heading with what stands below it.
 *
 * @property changesAt as in [Timed].
 */
data class Heading(val title: Sentence, val text: Sentence? = null, val changesAt: Long? = null)

internal fun say(resource: Int, vararg with: Filling) = Sentence(resource, null, with.asList())
internal fun count(resource: Int, count: Long, vararg with: Filling) = Sentence(resource, count, with.asList())
internal fun words(resource: Int, vararg with: Filling) = Filling.Words(say(resource, *with))
internal fun number(number: Long) = Filling.Number(number)

/** A finished line from the computer, kept on one line so it can't change the layout of the words around it. */
internal fun reported(text: String?): Sentence? = visible(text)?.let { say(R.string.name_alone, Filling.Reported(it)) }

/** Two short sentences in one line, as in "Connected · 2 Fonsos". */
fun Sentence.then(next: Sentence?): Sentence =
    if (next == null) this else say(R.string.parts, Filling.Words(this), Filling.Words(next))

/**
 * What something is called, or null when nothing of it can be seen.
 *
 * A name comes from somebody else's computer. A line break in it would tear a sentence apart, and a mark that turns the direction
 * of writing would turn everything behind it, too. So they are taken out.
 */
internal fun nameOf(text: String?): Filling.Name? = visible(text)?.let(Filling::Name)

internal fun folderOf(text: String?): Filling.Folder? = visible(text)?.let(Filling::Folder)

/** Somebody's own words for a place between quotation marks, or null when nothing of them can be seen. */
internal fun quoted(text: String?): Filling.Quoted? = visible(text)?.let(Filling::Quoted)

/**
 * What somebody else has written, for a sentence that is made of several such pieces. Unlike [nameOf] it keeps one space at either end,
 * because that's what stands between two pieces.
 */
internal fun pieceOf(text: String): Filling.Quoted {
    val inside = visible(text) ?: return Filling.Quoted(if (text.isEmpty()) "" else " ")
    val before = if (Character.isWhitespace(text.first())) " " else ""
    val behind = if (Character.isWhitespace(text.last())) " " else ""
    return Filling.Quoted(before + inside + behind)
}

private fun visible(text: String?): String? {
    if (text == null) return null
    val seen = StringBuilder(text.length)
    text.codePoints().forEach { sign ->
        when (Character.getType(sign).toByte()) {
            Character.SPACE_SEPARATOR, Character.LINE_SEPARATOR, Character.PARAGRAPH_SEPARATOR -> seen.append(' ')
            Character.CONTROL -> if (Character.isWhitespace(sign)) seen.append(' ')
            // The one that joins several signs to one, as in most families of emoji, has to stay.
            Character.FORMAT -> if (sign == JOINER) seen.appendCodePoint(sign)
            Character.UNASSIGNED, Character.PRIVATE_USE, Character.SURROGATE -> {}
            else -> seen.appendCodePoint(sign)
        }
    }
    return seen.trim { it == ' ' || it.code == JOINER }.replace(SPACES, " ").ifEmpty { null }
}

private const val JOINER = 0x200D
private val SPACES = Regex(" {2,}")

/**
 * Makes texts of sentences. In the app it reads Android's resources, see [textsOf]. The tests have one that reads `strings.xml`
 * itself, so everything but the reading is the same.
 */
abstract class Texts {
    /** The string as it stands in the resources. */
    protected abstract fun string(resource: Int): String

    /** The form of the plural for this number, as it stands in the resources. */
    protected abstract fun plural(resource: Int, count: Int): String

    /** How a number with decimals is written, without a mark between the thousands. */
    protected abstract fun decimal(number: Double): String

    /** How an amount is written, with a mark between the thousands and exactly as many digits behind the point as it has. */
    protected abstract fun amount(amount: BigDecimal): String

    protected open fun relative(time: Filling.Relative): String = write(time.fallback)

    protected open fun list(items: List<String>, alternatives: Boolean): String {
        fun join(resource: Int, vararg with: String) = PLACE.replace(string(resource)) { with[it.groupValues[1].toInt() - 1] }
        if (alternatives) {
            val before = items.dropLast(1).reduce { all, next -> join(R.string.list_comma, all, next) }
            return join(R.string.flow_or, before, items.last())
        }
        return when (items.size) {
            2 -> join(R.string.list_two, items[0], items[1])
            3 -> join(R.string.list_three, items[0], items[1], items[2])
            else -> {
                val last = items.takeLast(4)
                val end = join(R.string.list_four, last[0], last[1], last[2], last[3])
                items.dropLast(4).foldRight(end) { one, rest -> join(R.string.list_comma, one, rest) }
            }
        }
    }

    /** The language of these texts. */
    open val languageLocale: Locale get() = Locale.ENGLISH

    /** The finished text. */
    fun write(sentence: Sentence): String {
        val count = sentence.count
        val pattern = if (count == null) string(sentence.resource) else plural(sentence.resource, count.coerceIn(0, Int.MAX_VALUE.toLong()).toInt())
        val counted = listOfNotNull(count?.toString())
        val with = counted + sentence.with.map(::write)
        return if (with.isEmpty()) pattern else PLACE.replace(pattern) { with[it.groupValues[1].toInt() - 1] }
    }

    /** The finished text, or somebody's own words as they are. */
    fun write(line: Line): String = when (line) {
        is Line.Own -> line.text
        is Line.Ours -> write(line.sentence)
    }

    private fun write(filling: Filling): String = when (filling) {
        is Filling.Name -> writeName(filling)
        is Filling.Quoted -> apart(filling.text)
        is Filling.Reported -> apart(filling.text)
        is Filling.Plain -> filling.text
        is Filling.Folder -> apart(filling.text)
        is Filling.Number -> filling.number.toString()
        is Filling.LocalNumber -> NumberFormat.getIntegerInstance(languageLocale).format(BigInteger(filling.number.toString()))
        is Filling.Exact -> filling.text
        is Filling.Decimal -> decimal(filling.number)
        is Filling.Amount -> amount(filling.amount)
        is Filling.Pieces -> filling.pieces.joinToString("", transform = ::write)
        is Filling.Listed -> list(filling.items.map(::write), filling.alternatives)
        // It has the month and the day in the language of the phone.
        is Filling.Time -> apart(filling.text)
        is Filling.Span -> write(filling.sentence)
        is Filling.Relative -> relative(filling)
        is Filling.Language -> languageName(filling.tag, languageLocale)?.let(::apart) ?: write(filling.fallback)
        is Filling.Words -> write(filling.sentence)
    }

    private fun writeName(name: Filling.Name): String {
        val text = name.unnamed?.let { string(it.resource) } ?: name.text
        val mark = name.mark ?: return apart(text)
        // A computer's distinguishing mark stays outside the direction of its name.
        return PLACE.replace(string(R.string.computer_marked)) {
            apart(if (it.groupValues[1] == "1") text else mark)
        }
    }

    /**
     * Keeps words that are written from the right to the left from mixing with the sentence around them. The two signs can't be
     * seen, and other words don't get them.
     */
    private fun apart(text: String): String =
        if (Bidi.requiresBidi(text.toCharArray(), 0, text.length)) "\u2068$text\u2069" else text

    private companion object {
        /** A place in a string of the resources, such as `%1$s` or `%2$d`. */
        val PLACE = Regex("%(\\d+)\\$[sd]")
    }
}

internal fun languageName(tag: String?, inLanguage: Locale): String? {
    if (tag.isNullOrBlank()) return null
    val locale = try { Locale.Builder().setLanguageTag(tag).build() } catch (_: IllformedLocaleException) { return null }
    return locale.getDisplayLanguage(inLanguage).takeUnless { it.isBlank() || it.equals(locale.language, ignoreCase = true) }
}
