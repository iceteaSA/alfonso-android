// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.addcomputerpage.PageWords as PageWordsOfAddcomputerpage
import io.cortexkit.alfonso.bridge.addcomputerpage.RowKey as RowKeyOfAddcomputerpage
import io.cortexkit.alfonso.bridge.addcomputerpage.RowWords as RowWordsOfAddcomputerpage
import io.cortexkit.alfonso.bridge.addcomputerpage.Says as SaysOfAddcomputerpage
import io.cortexkit.alfonso.bridge.flat.InAddcomputerpagePageWords as FlatInAddcomputerpagePageWords
import io.cortexkit.alfonso.bridge.flat.InAddcomputerpageRowKey as FlatInAddcomputerpageRowKey
import io.cortexkit.alfonso.bridge.flat.InAddcomputerpageRowKeyVariant as FlatInAddcomputerpageRowKeyVariant
import io.cortexkit.alfonso.bridge.flat.InAddcomputerpageRowWords as FlatInAddcomputerpageRowWords
import io.cortexkit.alfonso.bridge.flat.InAddcomputerpageSays as FlatInAddcomputerpageSays
import io.cortexkit.alfonso.bridge.flat.InAddcomputerpageSaysVariant as FlatInAddcomputerpageSaysVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class AddcomputerpageDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inAddcomputerpagePageWords(from: PageWordsOfAddcomputerpage): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val strong = from.strong?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val texts = places(from.texts) { all.sentences.inSentencesSentence(it) }
        val heading = from.heading?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val rows = places(from.rows) { inAddcomputerpageRowWords(it) }
        val below = places(from.below) { all.sentences.inSentencesSentence(it) }
        val note = from.note?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val main = from.main?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val second = from.second?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInAddcomputerpagePageWords.startInAddcomputerpagePageWords(to)
        FlatInAddcomputerpagePageWords.addTitle(to, title)
        FlatInAddcomputerpagePageWords.addStrong(to, strong)
        FlatInAddcomputerpagePageWords.addTexts(to, texts)
        FlatInAddcomputerpagePageWords.addHeading(to, heading)
        FlatInAddcomputerpagePageWords.addRows(to, rows)
        FlatInAddcomputerpagePageWords.addBelow(to, below)
        FlatInAddcomputerpagePageWords.addNote(to, note)
        FlatInAddcomputerpagePageWords.addMain(to, main)
        FlatInAddcomputerpagePageWords.addSecond(to, second)
        return FlatInAddcomputerpagePageWords.endInAddcomputerpagePageWords(to)
    }

    fun inAddcomputerpageRowWords(from: RowWordsOfAddcomputerpage): Int {
        val key = inAddcomputerpageRowKey(from.key)
        val name = all.sentences.inSentencesSentence(from.name)
        val says = from.says?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInAddcomputerpageRowWords.startInAddcomputerpageRowWords(to)
        FlatInAddcomputerpageRowWords.addKey(to, key)
        FlatInAddcomputerpageRowWords.addName(to, name)
        FlatInAddcomputerpageRowWords.addSays(to, says)
        return FlatInAddcomputerpageRowWords.endInAddcomputerpageRowWords(to)
    }

    fun inAddcomputerpageRowKey(from: RowKeyOfAddcomputerpage): Int = when (from) {
        is RowKeyOfAddcomputerpage.Computer -> {
            val text = text(from.text)
            FlatInAddcomputerpageRowKey.startInAddcomputerpageRowKey(to)
            FlatInAddcomputerpageRowKey.addVariant(to, FlatInAddcomputerpageRowKeyVariant.Computer)
            FlatInAddcomputerpageRowKey.addText(to, text)
            FlatInAddcomputerpageRowKey.endInAddcomputerpageRowKey(to)
        }
        RowKeyOfAddcomputerpage.ThisDevice -> {
            FlatInAddcomputerpageRowKey.startInAddcomputerpageRowKey(to)
            FlatInAddcomputerpageRowKey.addVariant(to, FlatInAddcomputerpageRowKeyVariant.ThisDevice)
            FlatInAddcomputerpageRowKey.endInAddcomputerpageRowKey(to)
        }
    }

    fun inAddcomputerpageSays(from: SaysOfAddcomputerpage): Int = when (from) {
        SaysOfAddcomputerpage.OnNow -> {
            FlatInAddcomputerpageSays.startInAddcomputerpageSays(to)
            FlatInAddcomputerpageSays.addVariant(to, FlatInAddcomputerpageSaysVariant.OnNow)
            FlatInAddcomputerpageSays.endInAddcomputerpageSays(to)
        }
        SaysOfAddcomputerpage.WhenOnAgain -> {
            FlatInAddcomputerpageSays.startInAddcomputerpageSays(to)
            FlatInAddcomputerpageSays.addVariant(to, FlatInAddcomputerpageSaysVariant.WhenOnAgain)
            FlatInAddcomputerpageSays.endInAddcomputerpageSays(to)
        }
        SaysOfAddcomputerpage.Connected -> {
            FlatInAddcomputerpageSays.startInAddcomputerpageSays(to)
            FlatInAddcomputerpageSays.addVariant(to, FlatInAddcomputerpageSaysVariant.Connected)
            FlatInAddcomputerpageSays.endInAddcomputerpageSays(to)
        }
        SaysOfAddcomputerpage.ConnectsWhenOn -> {
            FlatInAddcomputerpageSays.startInAddcomputerpageSays(to)
            FlatInAddcomputerpageSays.addVariant(to, FlatInAddcomputerpageSaysVariant.ConnectsWhenOn)
            FlatInAddcomputerpageSays.endInAddcomputerpageSays(to)
        }
        is SaysOfAddcomputerpage.LetsInAt -> {
            FlatInAddcomputerpageSays.startInAddcomputerpageSays(to)
            FlatInAddcomputerpageSays.addVariant(to, FlatInAddcomputerpageSaysVariant.LetsInAt)
            FlatInAddcomputerpageSays.addNumber(to, from.number)
            FlatInAddcomputerpageSays.endInAddcomputerpageSays(to)
        }
        SaysOfAddcomputerpage.AsksThere -> {
            FlatInAddcomputerpageSays.startInAddcomputerpageSays(to)
            FlatInAddcomputerpageSays.addVariant(to, FlatInAddcomputerpageSaysVariant.AsksThere)
            FlatInAddcomputerpageSays.endInAddcomputerpageSays(to)
        }
        SaysOfAddcomputerpage.NotTaken -> {
            FlatInAddcomputerpageSays.startInAddcomputerpageSays(to)
            FlatInAddcomputerpageSays.addVariant(to, FlatInAddcomputerpageSaysVariant.NotTaken)
            FlatInAddcomputerpageSays.endInAddcomputerpageSays(to)
        }
        SaysOfAddcomputerpage.NeedsUpdate -> {
            FlatInAddcomputerpageSays.startInAddcomputerpageSays(to)
            FlatInAddcomputerpageSays.addVariant(to, FlatInAddcomputerpageSaysVariant.NeedsUpdate)
            FlatInAddcomputerpageSays.endInAddcomputerpageSays(to)
        }
    }
}
