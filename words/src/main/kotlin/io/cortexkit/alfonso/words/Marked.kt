package io.cortexkit.alfonso.words

// What somebody else has written, for the pages on which almost every line has some of it: the names of plugins, flows and
// programs, and a computer's own sentences.

/** Somebody else's words for a place between quotation marks. The marks have to have something between them, so nothing to see is "…". */
internal fun marked(text: String?): Filling = quoted(text) ?: Filling.Quoted("…")

/** Somebody else's words as a line of their own, or null when nothing of them can be seen. */
internal fun own(text: String?): Line? = text?.takeIf { quoted(it) != null }?.let(Line::Own)

/**
 * A name that somebody else has given, such as that of a saved key. A plain one stands in the sentence as it is, "Delete printer-api". Any other
 * one brings its quotation marks along, so **the sentence has none of its own.**
 */
internal fun plainOrMarked(text: String?): Filling = plainOrMarked(text, PLAIN)

/** The same for an address or a path, which can also have ":" and "/" in it. */
internal fun plainAddressOrMarked(text: String?): Filling = plainOrMarked(text, PLAIN_ADDRESS)

private fun plainOrMarked(text: String?, plain: Regex): Filling =
    if (text != null && plain.matches(text)) Filling.Plain(text) else words(R.string.quoted, marked(text))

// Something with a space can be a sentence, and a letter of another alphabet or a sign that nobody sees can look like something else.
private val PLAIN = Regex("[A-Za-z0-9._-]*[A-Za-z0-9][A-Za-z0-9._-]*")
private val PLAIN_ADDRESS = Regex("[A-Za-z0-9._:/-]*[A-Za-z0-9][A-Za-z0-9._:/-]*")

/** Somebody else's words alone, between the quotation marks of the app's language, where nothing beside them says whose they are. */
fun quotedAlone(text: String): Sentence = say(R.string.quoted, Filling.Quoted(text))
