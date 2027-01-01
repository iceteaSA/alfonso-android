// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InRemovecomputerButton as FlatInRemovecomputerButton
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerCard as FlatInRemovecomputerCard
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerCardVariant as FlatInRemovecomputerCardVariant
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerKeyNames as FlatInRemovecomputerKeyNames
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerKeyPage as FlatInRemovecomputerKeyPage
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerKeyRow as FlatInRemovecomputerKeyRow
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerKeysLeft as FlatInRemovecomputerKeysLeft
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerPage as FlatInRemovecomputerPage
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.removecomputer.Button as ButtonOfRemovecomputer
import io.cortexkit.alfonso.bridge.removecomputer.Card as CardOfRemovecomputer
import io.cortexkit.alfonso.bridge.removecomputer.KeyNames as KeyNamesOfRemovecomputer
import io.cortexkit.alfonso.bridge.removecomputer.KeyPage as KeyPageOfRemovecomputer
import io.cortexkit.alfonso.bridge.removecomputer.KeyRow as KeyRowOfRemovecomputer
import io.cortexkit.alfonso.bridge.removecomputer.KeysLeft as KeysLeftOfRemovecomputer
import io.cortexkit.alfonso.bridge.removecomputer.Page as PageOfRemovecomputer
import io.cortexkit.alfonso.bridge.removecomputer.Press as PressOfRemovecomputer

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class RemovecomputerReader(private val all: DownReader) {
    private val inRemovecomputerButtonLabel = FlatInSentencesSentence()
    private val inRemovecomputerCardKeysNames = FlatInRemovecomputerKeyNames()
    private val inRemovecomputerCardKeysOpen = FlatInSentencesSentence()
    private val inRemovecomputerCardKeysText = FlatInSentencesSentence()
    private val inRemovecomputerCardKeysTitle = FlatInSentencesSentence()
    private val inRemovecomputerCardListPoints = FlatInSentencesSentence()
    private val inRemovecomputerCardListTitle = FlatInSentencesSentence()
    private val inRemovecomputerCardLostSentence = FlatInSentencesSentence()
    private val inRemovecomputerCardOthersRemove = FlatInSentencesSentence()
    private val inRemovecomputerCardOthersText = FlatInSentencesSentence()
    private val inRemovecomputerCardOthersTitle = FlatInSentencesSentence()
    private val inRemovecomputerKeyNamesIncomplete = FlatInSentencesSentence()
    private val inRemovecomputerKeyNamesMore = FlatInSentencesSentence()
    private val inRemovecomputerKeyNamesOpen = FlatInSentencesSentence()
    private val inRemovecomputerKeyNamesRows = FlatInRemovecomputerKeyRow()
    private val inRemovecomputerKeyPageDelete = FlatInSentencesSentence()
    private val inRemovecomputerKeyPageIncomplete = FlatInSentencesSentence()
    private val inRemovecomputerKeyPageRows = FlatInRemovecomputerKeyRow()
    private val inRemovecomputerKeyPageText = FlatInSentencesSentence()
    private val inRemovecomputerKeyPageTitle = FlatInSentencesSentence()
    private val inRemovecomputerKeyRowKind = FlatInSentencesSentence()
    private val inRemovecomputerKeyRowState = FlatInSentencesSentence()
    private val inRemovecomputerKeysLeftText = FlatInSentencesSentence()
    private val inRemovecomputerKeysLeftTitle = FlatInSentencesSentence()
    private val inRemovecomputerPageButton = FlatInRemovecomputerButton()
    private val inRemovecomputerPageCards = FlatInRemovecomputerCard()
    private val inRemovecomputerPageClose = FlatInSentencesSentence()
    private val inRemovecomputerPageLines = FlatInSentencesSentence()
    private val inRemovecomputerPageText = FlatInSentencesSentence()
    private val inRemovecomputerPageTitle = FlatInSentencesSentence()

    fun inRemovecomputerPage(from: FlatInRemovecomputerPage): PageOfRemovecomputer = PageOfRemovecomputer(
        title = all.sentences.inSentencesSentence(from.title(inRemovecomputerPageTitle)),
        text = from.text(inRemovecomputerPageText)?.let { all.sentences.inSentencesSentence(it) },
        cards = list(from.cardsLength()) { inRemovecomputerCard(from.cards(inRemovecomputerPageCards, it)) },
        lines = list(from.linesLength()) { all.sentences.inSentencesSentence(from.lines(inRemovecomputerPageLines, it)) },
        button = from.button(inRemovecomputerPageButton)?.let { inRemovecomputerButton(it) },
        close = all.sentences.inSentencesSentence(from.close(inRemovecomputerPageClose)),
    )

    fun inRemovecomputerCard(from: FlatInRemovecomputerCard): CardOfRemovecomputer = when (val variant = from.variant()) {
        FlatInRemovecomputerCardVariant.List -> CardOfRemovecomputer.List(
            title = all.sentences.inSentencesSentence(from.title(inRemovecomputerCardListTitle)),
            points = list(from.pointsLength()) { all.sentences.inSentencesSentence(from.points(inRemovecomputerCardListPoints, it)) },
        )
        FlatInRemovecomputerCardVariant.Lost -> CardOfRemovecomputer.Lost(
            sentence = all.sentences.inSentencesSentence(from.sentence(inRemovecomputerCardLostSentence)),
        )
        FlatInRemovecomputerCardVariant.Others -> CardOfRemovecomputer.Others(
            title = all.sentences.inSentencesSentence(from.title(inRemovecomputerCardOthersTitle)),
            text = all.sentences.inSentencesSentence(from.text(inRemovecomputerCardOthersText)),
            remove = all.sentences.inSentencesSentence(from.remove(inRemovecomputerCardOthersRemove)),
        )
        FlatInRemovecomputerCardVariant.Keys -> CardOfRemovecomputer.Keys(
            title = all.sentences.inSentencesSentence(from.title(inRemovecomputerCardKeysTitle)),
            text = all.sentences.inSentencesSentence(from.text(inRemovecomputerCardKeysText)),
            names = from.names(inRemovecomputerCardKeysNames)?.let { inRemovecomputerKeyNames(it) },
            open = all.sentences.inSentencesSentence(from.open(inRemovecomputerCardKeysOpen)),
        )
        else -> throw BadBytes("CardOfRemovecomputer $variant")
    }

    fun inRemovecomputerKeyNames(from: FlatInRemovecomputerKeyNames): KeyNamesOfRemovecomputer = KeyNamesOfRemovecomputer(
        rows = list(from.rowsLength()) { inRemovecomputerKeyRow(from.rows(inRemovecomputerKeyNamesRows, it)) },
        more = from.more(inRemovecomputerKeyNamesMore)?.let { all.sentences.inSentencesSentence(it) },
        incomplete = all.sentences.inSentencesSentence(from.incomplete(inRemovecomputerKeyNamesIncomplete)),
        open = all.sentences.inSentencesSentence(from.open(inRemovecomputerKeyNamesOpen)),
    )

    fun inRemovecomputerKeyRow(from: FlatInRemovecomputerKeyRow): KeyRowOfRemovecomputer = KeyRowOfRemovecomputer(
        name = from.name(),
        kind = from.kind(inRemovecomputerKeyRowKind)?.let { all.sentences.inSentencesSentence(it) },
        changed = from.changed(),
        state = all.sentences.inSentencesSentence(from.state(inRemovecomputerKeyRowState)),
    )

    fun inRemovecomputerButton(from: FlatInRemovecomputerButton): ButtonOfRemovecomputer = ButtonOfRemovecomputer(
        press = inRemovecomputerPress(from.press()),
        label = all.sentences.inSentencesSentence(from.label(inRemovecomputerButtonLabel)),
        works = from.works(),
    )

    fun inRemovecomputerPress(number: Int): PressOfRemovecomputer = PressOfRemovecomputer.entries[number]

    fun inRemovecomputerKeysLeft(from: FlatInRemovecomputerKeysLeft): KeysLeftOfRemovecomputer = KeysLeftOfRemovecomputer(
        title = all.sentences.inSentencesSentence(from.title(inRemovecomputerKeysLeftTitle)),
        text = all.sentences.inSentencesSentence(from.text(inRemovecomputerKeysLeftText)),
    )

    fun inRemovecomputerKeyPage(from: FlatInRemovecomputerKeyPage): KeyPageOfRemovecomputer = KeyPageOfRemovecomputer(
        title = all.sentences.inSentencesSentence(from.title(inRemovecomputerKeyPageTitle)),
        text = all.sentences.inSentencesSentence(from.text(inRemovecomputerKeyPageText)),
        rows = list(from.rowsLength()) { inRemovecomputerKeyRow(from.rows(inRemovecomputerKeyPageRows, it)) },
        incomplete = all.sentences.inSentencesSentence(from.incomplete(inRemovecomputerKeyPageIncomplete)),
        delete = all.sentences.inSentencesSentence(from.delete(inRemovecomputerKeyPageDelete)),
    )
}
