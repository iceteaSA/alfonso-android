// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.computers.ComputerParts as ComputerPartsOfComputers
import io.cortexkit.alfonso.bridge.computers.EndWord as EndWordOfComputers
import io.cortexkit.alfonso.bridge.computers.InList as InListOfComputers
import io.cortexkit.alfonso.bridge.computers.NewPart as NewPartOfComputers
import io.cortexkit.alfonso.bridge.computers.Opened as OpenedOfComputers
import io.cortexkit.alfonso.bridge.computers.Page as PageOfComputers
import io.cortexkit.alfonso.bridge.computers.PartLine as PartLineOfComputers
import io.cortexkit.alfonso.bridge.computers.PartsGroup as PartsGroupOfComputers
import io.cortexkit.alfonso.bridge.computers.Pulls as PullsOfComputers
import io.cortexkit.alfonso.bridge.computers.Served as ServedOfComputers
import io.cortexkit.alfonso.bridge.computers.UpdatesOf as UpdatesOfOfComputers
import io.cortexkit.alfonso.bridge.computers.UpdatesPage as UpdatesPageOfComputers
import io.cortexkit.alfonso.bridge.computers.UpdatesRow as UpdatesRowOfComputers
import io.cortexkit.alfonso.bridge.computers.VersionNotes as VersionNotesOfComputers
import io.cortexkit.alfonso.bridge.flat.InComputersComputerParts as FlatInComputersComputerParts
import io.cortexkit.alfonso.bridge.flat.InComputersEndWord as FlatInComputersEndWord
import io.cortexkit.alfonso.bridge.flat.InComputersInList as FlatInComputersInList
import io.cortexkit.alfonso.bridge.flat.InComputersNewPart as FlatInComputersNewPart
import io.cortexkit.alfonso.bridge.flat.InComputersOpened as FlatInComputersOpened
import io.cortexkit.alfonso.bridge.flat.InComputersPage as FlatInComputersPage
import io.cortexkit.alfonso.bridge.flat.InComputersPartLine as FlatInComputersPartLine
import io.cortexkit.alfonso.bridge.flat.InComputersPartsGroup as FlatInComputersPartsGroup
import io.cortexkit.alfonso.bridge.flat.InComputersServed as FlatInComputersServed
import io.cortexkit.alfonso.bridge.flat.InComputersUpdatesOf as FlatInComputersUpdatesOf
import io.cortexkit.alfonso.bridge.flat.InComputersUpdatesPage as FlatInComputersUpdatesPage
import io.cortexkit.alfonso.bridge.flat.InComputersUpdatesRow as FlatInComputersUpdatesRow
import io.cortexkit.alfonso.bridge.flat.InComputersVersionNotes as FlatInComputersVersionNotes
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.InWordsWritten as FlatInWordsWritten

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ComputersReader(private val all: DownReader) {
    private val inComputersComputerPartsBelow = FlatInComputersEndWord()
    private val inComputersComputerPartsGroups = FlatInComputersPartsGroup()
    private val inComputersComputerPartsOn = FlatInSentencesSentence()
    private val inComputersComputerPartsStands = FlatInSentencesSentence()
    private val inComputersEndWordWords = FlatInSentencesSentence()
    private val inComputersInListEnd = FlatInComputersEndWord()
    private val inComputersNewPartComesWith = FlatInSentencesSentence()
    private val inComputersNewPartOpened = FlatInComputersOpened()
    private val inComputersNewPartVersions = FlatInSentencesSentence()
    private val inComputersOpenedComesWith = FlatInSentencesSentence()
    private val inComputersOpenedNotes = FlatInComputersVersionNotes()
    private val inComputersOpenedOlder = FlatInSentencesSentence()
    private val inComputersOpenedOthers = FlatInSentencesSentence()
    private val inComputersPageComputers = FlatInComputersComputerParts()
    private val inComputersPageList = FlatInComputersInList()
    private val inComputersPageUpdates = FlatInComputersUpdatesPage()
    private val inComputersPageUpdatesRow = FlatInComputersUpdatesRow()
    private val inComputersPartLineNewestOn = FlatInSentencesSentence()
    private val inComputersPartLineServed = FlatInComputersServed()
    private val inComputersPartLineVersion = FlatInSentencesSentence()
    private val inComputersPartLineWrong = FlatInSentencesSentence()
    private val inComputersPartsGroupHeading = FlatInSentencesSentence()
    private val inComputersPartsGroupRows = FlatInComputersPartLine()
    private val inComputersUpdatesOfBelow = FlatInSentencesSentence()
    private val inComputersUpdatesOfEnd = FlatInSentencesSentence()
    private val inComputersUpdatesOfServed = FlatInComputersServed()
    private val inComputersUpdatesPageComputers = FlatInComputersUpdatesOf()
    private val inComputersUpdatesPageNewIt = FlatInComputersNewPart()
    private val inComputersUpdatesPageTitle = FlatInSentencesSentence()
    private val inComputersUpdatesPageWhatsNew = FlatInSentencesSentence()
    private val inComputersUpdatesPageYourComputers = FlatInSentencesSentence()
    private val inComputersUpdatesRowBelow = FlatInSentencesSentence()
    private val inComputersUpdatesRowTitle = FlatInSentencesSentence()
    private val inComputersVersionNotesWords = FlatInWordsWritten()

    fun inComputersPage(from: FlatInComputersPage): PageOfComputers = PageOfComputers(
        pulls = inComputersPulls(from.pulls()),
        updatesRow = from.updatesRow(inComputersPageUpdatesRow)?.let { inComputersUpdatesRow(it) },
        list = list(from.listLength()) { inComputersInList(from.list(inComputersPageList, it)) },
        computers = list(from.computersLength()) { inComputersComputerParts(from.computers(inComputersPageComputers, it)) },
        updates = from.updates(inComputersPageUpdates)?.let { inComputersUpdatesPage(it) },
    )

    fun inComputersPulls(number: Int): PullsOfComputers = PullsOfComputers.entries[number]

    fun inComputersUpdatesRow(from: FlatInComputersUpdatesRow): UpdatesRowOfComputers = UpdatesRowOfComputers(
        title = all.sentences.inSentencesSentence(from.title(inComputersUpdatesRowTitle)),
        below = all.sentences.inSentencesSentence(from.below(inComputersUpdatesRowBelow)),
    )

    fun inComputersInList(from: FlatInComputersInList): InListOfComputers = InListOfComputers(
        computer = ComputerKey(from.computer()),
        end = inComputersEndWord(from.end(inComputersInListEnd)),
    )

    fun inComputersEndWord(from: FlatInComputersEndWord): EndWordOfComputers = EndWordOfComputers(
        words = all.sentences.inSentencesSentence(from.words(inComputersEndWordWords)),
        needsAttention = from.needsAttention(),
    )

    fun inComputersComputerParts(from: FlatInComputersComputerParts): ComputerPartsOfComputers = ComputerPartsOfComputers(
        computer = ComputerKey(from.computer()),
        name = from.name(),
        version = from.version(),
        below = from.below(inComputersComputerPartsBelow)?.let { inComputersEndWord(it) },
        on = all.sentences.inSentencesSentence(from.on(inComputersComputerPartsOn)),
        stands = from.stands(inComputersComputerPartsStands)?.let { all.sentences.inSentencesSentence(it) },
        groups = list(from.groupsLength()) { inComputersPartsGroup(from.groups(inComputersComputerPartsGroups, it)) },
        isAwaited = from.isAwaited(),
    )

    fun inComputersPartsGroup(from: FlatInComputersPartsGroup): PartsGroupOfComputers = PartsGroupOfComputers(
        heading = all.sentences.inSentencesSentence(from.heading(inComputersPartsGroupHeading)),
        rows = list(from.rowsLength()) { inComputersPartLine(from.rows(inComputersPartsGroupRows, it)) },
    )

    fun inComputersPartLine(from: FlatInComputersPartLine): PartLineOfComputers = PartLineOfComputers(
        part = from.part(),
        name = from.name(),
        version = from.version(inComputersPartLineVersion)?.let { all.sentences.inSentencesSentence(it) },
        isOlder = from.isOlder(),
        newestOn = from.newestOn(inComputersPartLineNewestOn)?.let { all.sentences.inSentencesSentence(it) },
        wrong = list(from.wrongLength()) { all.sentences.inSentencesSentence(from.wrong(inComputersPartLineWrong, it)) },
        served = from.served(inComputersPartLineServed)?.let { inComputersServed(it) },
    )

    fun inComputersServed(from: FlatInComputersServed): ServedOfComputers = ServedOfComputers(
        text = from.text(),
    )

    fun inComputersUpdatesPage(from: FlatInComputersUpdatesPage): UpdatesPageOfComputers = UpdatesPageOfComputers(
        title = all.sentences.inSentencesSentence(from.title(inComputersUpdatesPageTitle)),
        yourComputers = all.sentences.inSentencesSentence(from.yourComputers(inComputersUpdatesPageYourComputers)),
        computers = list(from.computersLength()) { inComputersUpdatesOf(from.computers(inComputersUpdatesPageComputers, it)) },
        whatsNew = all.sentences.inSentencesSentence(from.whatsNew(inComputersUpdatesPageWhatsNew)),
        new = list(from.newItLength()) { inComputersNewPart(from.newIt(inComputersUpdatesPageNewIt, it)) },
    )

    fun inComputersUpdatesOf(from: FlatInComputersUpdatesOf): UpdatesOfOfComputers = UpdatesOfOfComputers(
        computer = ComputerKey(from.computer()),
        end = from.end(inComputersUpdatesOfEnd)?.let { all.sentences.inSentencesSentence(it) },
        below = from.below(inComputersUpdatesOfBelow)?.let { all.sentences.inSentencesSentence(it) },
        served = from.served(inComputersUpdatesOfServed)?.let { inComputersServed(it) },
        isAway = from.isAway(),
    )

    fun inComputersNewPart(from: FlatInComputersNewPart): NewPartOfComputers = NewPartOfComputers(
        part = from.part(),
        name = from.name(),
        versions = all.sentences.inSentencesSentence(from.versions(inComputersNewPartVersions)),
        comesWith = from.comesWith(inComputersNewPartComesWith)?.let { all.sentences.inSentencesSentence(it) },
        opens = from.opens(),
        opened = from.opened(inComputersNewPartOpened)?.let { inComputersOpened(it) },
    )

    fun inComputersOpened(from: FlatInComputersOpened): OpenedOfComputers = OpenedOfComputers(
        isAwaited = from.isAwaited(),
        notes = list(from.notesLength()) { inComputersVersionNotes(from.notes(inComputersOpenedNotes, it)) },
        older = from.older(inComputersOpenedOlder)?.let { all.sentences.inSentencesSentence(it) },
        comesWith = from.comesWith(inComputersOpenedComesWith)?.let { all.sentences.inSentencesSentence(it) },
        others = from.others(inComputersOpenedOthers)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inComputersVersionNotes(from: FlatInComputersVersionNotes): VersionNotesOfComputers = VersionNotesOfComputers(
        version = from.version(),
        words = all.words.inWordsWritten(from.words(inComputersVersionNotesWords)),
    )
}
