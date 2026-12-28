package io.cortexkit.alfonso.approvals.legacy

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Of
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence as SharedSentence
import io.cortexkit.alfonso.words.Filling
import io.cortexkit.alfonso.words.Line
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.Timed
import io.cortexkit.alfonso.words.applicationSentence
import io.cortexkit.alfonso.words.fonsoName
import io.cortexkit.alfonso.words.partName
import io.cortexkit.alfonso.words.words

// The old fixture text uses the same sanitizing and formatting as other Android sentences.
internal fun say(resource: Int, vararg with: Filling) = Sentence(resource, null, with.asList())
internal fun count(resource: Int, count: Long, vararg with: Filling) = Sentence(resource, count, with.asList())
internal fun words(resource: Int, vararg with: Filling) = Filling.Words(say(resource, *with))
internal fun number(number: Long) = Filling.Number(number)
internal fun nameOf(text: String?): Filling.Name? = (fonsoName(text).with.singleOrNull() as? Filling.Name)?.takeIf { it.text.isNotEmpty() }
internal fun quoted(text: String?): Filling? = nameOf(text)?.text?.let { filling(Piece.Quote(it, null)) }
internal fun own(text: String?): Line? = text?.takeIf { nameOf(it) != null }?.let(Line::Own)
internal fun marked(text: String?): Filling = quoted(text) ?: filling(Piece.Quote("…", null))

private fun filling(piece: Piece): Filling =
    (SharedSentence(Language.English, listOf(piece)).applicationSentence().with.single() as Filling.Pieces).pieces.single()

private val PLAIN = Regex("[A-Za-z0-9._-]*[A-Za-z0-9][A-Za-z0-9._-]*")
private val ADDRESS = Regex("[A-Za-z0-9._:/-]*[A-Za-z0-9][A-Za-z0-9._:/-]*")
internal fun plainOrMarked(text: String?): Filling = plainOrMarked(text, PLAIN)
internal fun plainAddressOrMarked(text: String?): Filling = plainOrMarked(text, ADDRESS)
private fun plainOrMarked(text: String?, plain: Regex): Filling =
    if (text != null && plain.matches(text)) filling(Piece.Name(text, Of.Address, null)) else words(R.string.quoted, marked(text))

internal fun ComputerName?.named(): Filling? {
    val name = nameOf(this?.name) ?: return null
    val mark = nameOf(this?.mark) ?: return name
    return words(R.string.computer_marked, name, mark)
}

internal fun ComputerName?.inside(): Filling = named() ?: words(R.string.the_computer)
internal fun ComputerName?.first(): Filling = named() ?: words(R.string.the_computer_first)
internal fun theFonsoFirst(name: String?): Filling = nameOf(name) ?: words(R.string.the_fonso_first)
internal fun aFonso(name: String?): Filling = nameOf(name) ?: words(R.string.a_fonso)

internal fun knownPart(id: String): Filling? = partName(id).with.single() as? Filling.Words
internal fun partFirst(id: String): Filling = knownPart(id) ?: words(R.string.unnamed_service)
internal fun legacyPartName(id: String): Sentence = say(R.string.name_alone, partFirst(id))
internal fun part(id: String): Filling = partFirst(id)

internal fun listed(parts: List<Filling>): Filling? = when (parts.size) {
    0 -> null
    1 -> parts[0]
    2 -> words(R.string.list_two, parts[0], parts[1])
    3 -> words(R.string.list_three, parts[0], parts[1], parts[2])
    4 -> words(R.string.list_four, parts[0], parts[1], parts[2], parts[3])
    else -> words(R.string.list_comma, parts[0], listed(parts.drop(1))!!)
}

internal fun Sentence.always() = Timed(this, null)
internal inline fun Timed.inside(put: (Filling) -> Sentence) = Timed(put(Filling.Words(words)), changesAt)

internal fun countdown(until: Long, now: Long) = if (until <= now) null else Piece.Countdown(until).words(now)
