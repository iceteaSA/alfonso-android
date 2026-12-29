package io.cortexkit.alfonso.ui.checks

/**
 * What a page in another language has that the English one hasn't: words are longer there, and nobody who works on a page sees it.
 *
 * [lines] has a line for each text that is cut off, that has a word in two pieces or a mark in the wrong line, that lies over another one, that makes
 * a button higher, or that goes beyond the page, and for everything else that [Says] calls wrong. [stayed] has the texts that are the same letter for letter on both pages:
 * names and what somebody wrote belong there, and a sentence of the app doesn't.
 */
internal class Misfits(english: Says, its: Says) {
    val lines = ArrayList<String>()
    val stayed: List<String>

    init {
        // A longer text can push the last rows of a list off the page, and then the English one has no partner here.
        val before = english.drawn.associateBy { it.at }
        for (one in its.drawn) {
            val was = before[one.at]
            fun line(what: String) = "$what | ${one.place} | ${one.text}" + (was?.let { " | ${it.text}" } ?: " | (not on the English page)")
            if (one.cut != null && was?.cut == null) lines += line("cut off, ${one.fits} letters fit: ${one.cut}")
            if (one.broken != null && was?.broken == null) lines += line("a word is broken: ${one.broken}")
            if (one.misplaced != null && was?.misplaced == null) lines += line(one.misplaced)
            if (one.isInButton && was != null && was.isInButton && one.lines > was.lines) lines += line("a button has ${one.lines} lines and not ${was.lines}")
            if (one.beyond != null && was?.beyond == null) lines += line("wider than the page: ${one.beyond}")
        }
        // A text that is cut off is in the list already.
        lines += its.wrong.filter { " is cut off: " !in it && it !in english.wrong }.map { "wrong: $it" }
        val texts = english.drawn.mapTo(HashSet()) { it.text }
        stayed = its.drawn.map { it.text }.filter { text -> text in texts && text.any(Char::isLetter) }.distinct()
    }
}
