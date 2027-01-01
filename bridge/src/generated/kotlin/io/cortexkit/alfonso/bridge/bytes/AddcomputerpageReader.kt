// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.addcomputerpage.Field as FieldOfAddcomputerpage
import io.cortexkit.alfonso.bridge.addcomputerpage.Ground as GroundOfAddcomputerpage
import io.cortexkit.alfonso.bridge.addcomputerpage.Look as LookOfAddcomputerpage
import io.cortexkit.alfonso.bridge.addcomputerpage.PageWords as PageWordsOfAddcomputerpage
import io.cortexkit.alfonso.bridge.addcomputerpage.Press as PressOfAddcomputerpage
import io.cortexkit.alfonso.bridge.addcomputerpage.RowKey as RowKeyOfAddcomputerpage
import io.cortexkit.alfonso.bridge.addcomputerpage.RowWords as RowWordsOfAddcomputerpage
import io.cortexkit.alfonso.bridge.addcomputerpage.Says as SaysOfAddcomputerpage
import io.cortexkit.alfonso.bridge.addcomputerpage.Title as TitleOfAddcomputerpage
import io.cortexkit.alfonso.bridge.flat.InAddcomputerpagePageWords as FlatInAddcomputerpagePageWords
import io.cortexkit.alfonso.bridge.flat.InAddcomputerpageRowKey as FlatInAddcomputerpageRowKey
import io.cortexkit.alfonso.bridge.flat.InAddcomputerpageRowKeyVariant as FlatInAddcomputerpageRowKeyVariant
import io.cortexkit.alfonso.bridge.flat.InAddcomputerpageRowWords as FlatInAddcomputerpageRowWords
import io.cortexkit.alfonso.bridge.flat.InAddcomputerpageSays as FlatInAddcomputerpageSays
import io.cortexkit.alfonso.bridge.flat.InAddcomputerpageSaysVariant as FlatInAddcomputerpageSaysVariant
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class AddcomputerpageReader(private val all: DownReader) {
    private val inAddcomputerpagePageWordsBelow = FlatInSentencesSentence()
    private val inAddcomputerpagePageWordsHeading = FlatInSentencesSentence()
    private val inAddcomputerpagePageWordsMain = FlatInSentencesSentence()
    private val inAddcomputerpagePageWordsNote = FlatInSentencesSentence()
    private val inAddcomputerpagePageWordsRows = FlatInAddcomputerpageRowWords()
    private val inAddcomputerpagePageWordsSecond = FlatInSentencesSentence()
    private val inAddcomputerpagePageWordsStrong = FlatInSentencesSentence()
    private val inAddcomputerpagePageWordsTexts = FlatInSentencesSentence()
    private val inAddcomputerpagePageWordsTitle = FlatInSentencesSentence()
    private val inAddcomputerpageRowWordsKey = FlatInAddcomputerpageRowKey()
    private val inAddcomputerpageRowWordsName = FlatInSentencesSentence()
    private val inAddcomputerpageRowWordsSays = FlatInSentencesSentence()

    fun inAddcomputerpageTitle(number: Int): TitleOfAddcomputerpage = TitleOfAddcomputerpage.entries[number]

    fun inAddcomputerpageGround(number: Int): GroundOfAddcomputerpage = GroundOfAddcomputerpage.entries[number]

    fun inAddcomputerpageField(number: Int): FieldOfAddcomputerpage = FieldOfAddcomputerpage.entries[number]

    fun inAddcomputerpagePageWords(from: FlatInAddcomputerpagePageWords): PageWordsOfAddcomputerpage = PageWordsOfAddcomputerpage(
        title = all.sentences.inSentencesSentence(from.title(inAddcomputerpagePageWordsTitle)),
        strong = from.strong(inAddcomputerpagePageWordsStrong)?.let { all.sentences.inSentencesSentence(it) },
        texts = list(from.textsLength()) { all.sentences.inSentencesSentence(from.texts(inAddcomputerpagePageWordsTexts, it)) },
        heading = from.heading(inAddcomputerpagePageWordsHeading)?.let { all.sentences.inSentencesSentence(it) },
        rows = list(from.rowsLength()) { inAddcomputerpageRowWords(from.rows(inAddcomputerpagePageWordsRows, it)) },
        below = list(from.belowLength()) { all.sentences.inSentencesSentence(from.below(inAddcomputerpagePageWordsBelow, it)) },
        note = from.note(inAddcomputerpagePageWordsNote)?.let { all.sentences.inSentencesSentence(it) },
        main = from.main(inAddcomputerpagePageWordsMain)?.let { all.sentences.inSentencesSentence(it) },
        second = from.second(inAddcomputerpagePageWordsSecond)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inAddcomputerpageRowWords(from: FlatInAddcomputerpageRowWords): RowWordsOfAddcomputerpage = RowWordsOfAddcomputerpage(
        key = inAddcomputerpageRowKey(from.key(inAddcomputerpageRowWordsKey)),
        name = all.sentences.inSentencesSentence(from.name(inAddcomputerpageRowWordsName)),
        says = from.says(inAddcomputerpageRowWordsSays)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inAddcomputerpageRowKey(from: FlatInAddcomputerpageRowKey): RowKeyOfAddcomputerpage = when (val variant = from.variant()) {
        FlatInAddcomputerpageRowKeyVariant.Computer -> RowKeyOfAddcomputerpage.Computer(text = from.text())
        FlatInAddcomputerpageRowKeyVariant.ThisDevice -> RowKeyOfAddcomputerpage.ThisDevice
        else -> throw BadBytes("RowKeyOfAddcomputerpage $variant")
    }

    fun inAddcomputerpageSays(from: FlatInAddcomputerpageSays): SaysOfAddcomputerpage = when (val variant = from.variant()) {
        FlatInAddcomputerpageSaysVariant.OnNow -> SaysOfAddcomputerpage.OnNow
        FlatInAddcomputerpageSaysVariant.WhenOnAgain -> SaysOfAddcomputerpage.WhenOnAgain
        FlatInAddcomputerpageSaysVariant.Connected -> SaysOfAddcomputerpage.Connected
        FlatInAddcomputerpageSaysVariant.ConnectsWhenOn -> SaysOfAddcomputerpage.ConnectsWhenOn
        FlatInAddcomputerpageSaysVariant.LetsInAt -> SaysOfAddcomputerpage.LetsInAt(number = from.number())
        FlatInAddcomputerpageSaysVariant.AsksThere -> SaysOfAddcomputerpage.AsksThere
        FlatInAddcomputerpageSaysVariant.NotTaken -> SaysOfAddcomputerpage.NotTaken
        FlatInAddcomputerpageSaysVariant.NeedsUpdate -> SaysOfAddcomputerpage.NeedsUpdate
        else -> throw BadBytes("SaysOfAddcomputerpage $variant")
    }

    fun inAddcomputerpagePress(number: Int): PressOfAddcomputerpage = PressOfAddcomputerpage.entries[number]

    fun inAddcomputerpageLook(number: Int): LookOfAddcomputerpage = LookOfAddcomputerpage.entries[number]
}
