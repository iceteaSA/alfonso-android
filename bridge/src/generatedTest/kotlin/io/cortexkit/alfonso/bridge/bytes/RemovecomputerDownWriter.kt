// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerButton as FlatInRemovecomputerButton
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerCard as FlatInRemovecomputerCard
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerCardVariant as FlatInRemovecomputerCardVariant
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerKeyNames as FlatInRemovecomputerKeyNames
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerKeyPage as FlatInRemovecomputerKeyPage
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerKeyRow as FlatInRemovecomputerKeyRow
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerKeysLeft as FlatInRemovecomputerKeysLeft
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerPage as FlatInRemovecomputerPage
import io.cortexkit.alfonso.bridge.removecomputer.Button as ButtonOfRemovecomputer
import io.cortexkit.alfonso.bridge.removecomputer.Card as CardOfRemovecomputer
import io.cortexkit.alfonso.bridge.removecomputer.KeyNames as KeyNamesOfRemovecomputer
import io.cortexkit.alfonso.bridge.removecomputer.KeyPage as KeyPageOfRemovecomputer
import io.cortexkit.alfonso.bridge.removecomputer.KeyRow as KeyRowOfRemovecomputer
import io.cortexkit.alfonso.bridge.removecomputer.KeysLeft as KeysLeftOfRemovecomputer
import io.cortexkit.alfonso.bridge.removecomputer.Page as PageOfRemovecomputer

/** Each function puts one value into the buffer and returns its place there. */
internal class RemovecomputerDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inRemovecomputerPage(from: PageOfRemovecomputer): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val text = from.text?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val cards = places(from.cards) { inRemovecomputerCard(it) }
        val lines = places(from.lines) { all.sentences.inSentencesSentence(it) }
        val button = from.button?.let { inRemovecomputerButton(it) } ?: 0
        val close = all.sentences.inSentencesSentence(from.close)
        FlatInRemovecomputerPage.startInRemovecomputerPage(to)
        FlatInRemovecomputerPage.addTitle(to, title)
        FlatInRemovecomputerPage.addText(to, text)
        FlatInRemovecomputerPage.addCards(to, cards)
        FlatInRemovecomputerPage.addLines(to, lines)
        FlatInRemovecomputerPage.addButton(to, button)
        FlatInRemovecomputerPage.addClose(to, close)
        return FlatInRemovecomputerPage.endInRemovecomputerPage(to)
    }

    fun inRemovecomputerCard(from: CardOfRemovecomputer): Int = when (from) {
        is CardOfRemovecomputer.List -> {
            val title = all.sentences.inSentencesSentence(from.title)
            val points = places(from.points) { all.sentences.inSentencesSentence(it) }
            FlatInRemovecomputerCard.startInRemovecomputerCard(to)
            FlatInRemovecomputerCard.addVariant(to, FlatInRemovecomputerCardVariant.List)
            FlatInRemovecomputerCard.addTitle(to, title)
            FlatInRemovecomputerCard.addPoints(to, points)
            FlatInRemovecomputerCard.endInRemovecomputerCard(to)
        }
        is CardOfRemovecomputer.Lost -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatInRemovecomputerCard.startInRemovecomputerCard(to)
            FlatInRemovecomputerCard.addVariant(to, FlatInRemovecomputerCardVariant.Lost)
            FlatInRemovecomputerCard.addSentence(to, sentence)
            FlatInRemovecomputerCard.endInRemovecomputerCard(to)
        }
        is CardOfRemovecomputer.Others -> {
            val title = all.sentences.inSentencesSentence(from.title)
            val text = all.sentences.inSentencesSentence(from.text)
            val remove = all.sentences.inSentencesSentence(from.remove)
            FlatInRemovecomputerCard.startInRemovecomputerCard(to)
            FlatInRemovecomputerCard.addVariant(to, FlatInRemovecomputerCardVariant.Others)
            FlatInRemovecomputerCard.addTitle(to, title)
            FlatInRemovecomputerCard.addText(to, text)
            FlatInRemovecomputerCard.addRemove(to, remove)
            FlatInRemovecomputerCard.endInRemovecomputerCard(to)
        }
        is CardOfRemovecomputer.Keys -> {
            val title = all.sentences.inSentencesSentence(from.title)
            val text = all.sentences.inSentencesSentence(from.text)
            val names = from.names?.let { inRemovecomputerKeyNames(it) } ?: 0
            val open = all.sentences.inSentencesSentence(from.open)
            FlatInRemovecomputerCard.startInRemovecomputerCard(to)
            FlatInRemovecomputerCard.addVariant(to, FlatInRemovecomputerCardVariant.Keys)
            FlatInRemovecomputerCard.addTitle(to, title)
            FlatInRemovecomputerCard.addText(to, text)
            FlatInRemovecomputerCard.addNames(to, names)
            FlatInRemovecomputerCard.addOpen(to, open)
            FlatInRemovecomputerCard.endInRemovecomputerCard(to)
        }
    }

    fun inRemovecomputerKeyNames(from: KeyNamesOfRemovecomputer): Int {
        val rows = places(from.rows) { inRemovecomputerKeyRow(it) }
        val more = from.more?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val incomplete = all.sentences.inSentencesSentence(from.incomplete)
        val open = all.sentences.inSentencesSentence(from.open)
        FlatInRemovecomputerKeyNames.startInRemovecomputerKeyNames(to)
        FlatInRemovecomputerKeyNames.addRows(to, rows)
        FlatInRemovecomputerKeyNames.addMore(to, more)
        FlatInRemovecomputerKeyNames.addIncomplete(to, incomplete)
        FlatInRemovecomputerKeyNames.addOpen(to, open)
        return FlatInRemovecomputerKeyNames.endInRemovecomputerKeyNames(to)
    }

    fun inRemovecomputerKeyRow(from: KeyRowOfRemovecomputer): Int {
        val name = text(from.name)
        val kind = from.kind?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val state = all.sentences.inSentencesSentence(from.state)
        FlatInRemovecomputerKeyRow.startInRemovecomputerKeyRow(to)
        FlatInRemovecomputerKeyRow.addName(to, name)
        FlatInRemovecomputerKeyRow.addKind(to, kind)
        FlatInRemovecomputerKeyRow.addChanged(to, from.changed)
        FlatInRemovecomputerKeyRow.addState(to, state)
        return FlatInRemovecomputerKeyRow.endInRemovecomputerKeyRow(to)
    }

    fun inRemovecomputerButton(from: ButtonOfRemovecomputer): Int {
        val label = all.sentences.inSentencesSentence(from.label)
        FlatInRemovecomputerButton.startInRemovecomputerButton(to)
        FlatInRemovecomputerButton.addPress(to, from.press.ordinal)
        FlatInRemovecomputerButton.addLabel(to, label)
        FlatInRemovecomputerButton.addWorks(to, from.works)
        return FlatInRemovecomputerButton.endInRemovecomputerButton(to)
    }

    fun inRemovecomputerKeysLeft(from: KeysLeftOfRemovecomputer): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val text = all.sentences.inSentencesSentence(from.text)
        FlatInRemovecomputerKeysLeft.startInRemovecomputerKeysLeft(to)
        FlatInRemovecomputerKeysLeft.addTitle(to, title)
        FlatInRemovecomputerKeysLeft.addText(to, text)
        return FlatInRemovecomputerKeysLeft.endInRemovecomputerKeysLeft(to)
    }

    fun inRemovecomputerKeyPage(from: KeyPageOfRemovecomputer): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val text = all.sentences.inSentencesSentence(from.text)
        val rows = places(from.rows) { inRemovecomputerKeyRow(it) }
        val incomplete = all.sentences.inSentencesSentence(from.incomplete)
        val delete = all.sentences.inSentencesSentence(from.delete)
        FlatInRemovecomputerKeyPage.startInRemovecomputerKeyPage(to)
        FlatInRemovecomputerKeyPage.addTitle(to, title)
        FlatInRemovecomputerKeyPage.addText(to, text)
        FlatInRemovecomputerKeyPage.addRows(to, rows)
        FlatInRemovecomputerKeyPage.addIncomplete(to, incomplete)
        FlatInRemovecomputerKeyPage.addDelete(to, delete)
        return FlatInRemovecomputerKeyPage.endInRemovecomputerKeyPage(to)
    }
}
