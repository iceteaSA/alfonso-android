// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.computers.ComputerParts as ComputerPartsOfComputers
import io.cortexkit.alfonso.bridge.computers.EndWord as EndWordOfComputers
import io.cortexkit.alfonso.bridge.computers.InList as InListOfComputers
import io.cortexkit.alfonso.bridge.computers.NewPart as NewPartOfComputers
import io.cortexkit.alfonso.bridge.computers.Opened as OpenedOfComputers
import io.cortexkit.alfonso.bridge.computers.Page as PageOfComputers
import io.cortexkit.alfonso.bridge.computers.PartLine as PartLineOfComputers
import io.cortexkit.alfonso.bridge.computers.PartsGroup as PartsGroupOfComputers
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

/** Each function puts one value into the buffer and returns its place there. */
internal class ComputersDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inComputersPage(from: PageOfComputers): Int {
        val updatesRow = from.updatesRow?.let { inComputersUpdatesRow(it) } ?: 0
        val list = places(from.list) { inComputersInList(it) }
        val computers = places(from.computers) { inComputersComputerParts(it) }
        val updates = from.updates?.let { inComputersUpdatesPage(it) } ?: 0
        FlatInComputersPage.startInComputersPage(to)
        FlatInComputersPage.addPulls(to, from.pulls.ordinal)
        FlatInComputersPage.addUpdatesRow(to, updatesRow)
        FlatInComputersPage.addList(to, list)
        FlatInComputersPage.addComputers(to, computers)
        FlatInComputersPage.addUpdates(to, updates)
        return FlatInComputersPage.endInComputersPage(to)
    }

    fun inComputersUpdatesRow(from: UpdatesRowOfComputers): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val below = all.sentences.inSentencesSentence(from.below)
        FlatInComputersUpdatesRow.startInComputersUpdatesRow(to)
        FlatInComputersUpdatesRow.addTitle(to, title)
        FlatInComputersUpdatesRow.addBelow(to, below)
        return FlatInComputersUpdatesRow.endInComputersUpdatesRow(to)
    }

    fun inComputersInList(from: InListOfComputers): Int {
        val computer = text(from.computer.text)
        val end = inComputersEndWord(from.end)
        FlatInComputersInList.startInComputersInList(to)
        FlatInComputersInList.addComputer(to, computer)
        FlatInComputersInList.addEnd(to, end)
        return FlatInComputersInList.endInComputersInList(to)
    }

    fun inComputersEndWord(from: EndWordOfComputers): Int {
        val words = all.sentences.inSentencesSentence(from.words)
        FlatInComputersEndWord.startInComputersEndWord(to)
        FlatInComputersEndWord.addWords(to, words)
        FlatInComputersEndWord.addNeedsAttention(to, from.needsAttention)
        return FlatInComputersEndWord.endInComputersEndWord(to)
    }

    fun inComputersComputerParts(from: ComputerPartsOfComputers): Int {
        val computer = text(from.computer.text)
        val name = text(from.name)
        val version = from.version?.let { text(it) } ?: 0
        val below = from.below?.let { inComputersEndWord(it) } ?: 0
        val on = all.sentences.inSentencesSentence(from.on)
        val stands = from.stands?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val groups = places(from.groups) { inComputersPartsGroup(it) }
        FlatInComputersComputerParts.startInComputersComputerParts(to)
        FlatInComputersComputerParts.addComputer(to, computer)
        FlatInComputersComputerParts.addName(to, name)
        FlatInComputersComputerParts.addVersion(to, version)
        FlatInComputersComputerParts.addBelow(to, below)
        FlatInComputersComputerParts.addOn(to, on)
        FlatInComputersComputerParts.addStands(to, stands)
        FlatInComputersComputerParts.addGroups(to, groups)
        FlatInComputersComputerParts.addIsAwaited(to, from.isAwaited)
        return FlatInComputersComputerParts.endInComputersComputerParts(to)
    }

    fun inComputersPartsGroup(from: PartsGroupOfComputers): Int {
        val heading = all.sentences.inSentencesSentence(from.heading)
        val rows = places(from.rows) { inComputersPartLine(it) }
        FlatInComputersPartsGroup.startInComputersPartsGroup(to)
        FlatInComputersPartsGroup.addHeading(to, heading)
        FlatInComputersPartsGroup.addRows(to, rows)
        return FlatInComputersPartsGroup.endInComputersPartsGroup(to)
    }

    fun inComputersPartLine(from: PartLineOfComputers): Int {
        val part = text(from.part)
        val name = text(from.name)
        val version = from.version?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val newestOn = from.newestOn?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val wrong = places(from.wrong) { all.sentences.inSentencesSentence(it) }
        val served = from.served?.let { inComputersServed(it) } ?: 0
        FlatInComputersPartLine.startInComputersPartLine(to)
        FlatInComputersPartLine.addPart(to, part)
        FlatInComputersPartLine.addName(to, name)
        FlatInComputersPartLine.addVersion(to, version)
        FlatInComputersPartLine.addIsOlder(to, from.isOlder)
        FlatInComputersPartLine.addNewestOn(to, newestOn)
        FlatInComputersPartLine.addWrong(to, wrong)
        FlatInComputersPartLine.addServed(to, served)
        return FlatInComputersPartLine.endInComputersPartLine(to)
    }

    fun inComputersServed(from: ServedOfComputers): Int {
        val text = text(from.text)
        FlatInComputersServed.startInComputersServed(to)
        FlatInComputersServed.addText(to, text)
        return FlatInComputersServed.endInComputersServed(to)
    }

    fun inComputersUpdatesPage(from: UpdatesPageOfComputers): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val yourComputers = all.sentences.inSentencesSentence(from.yourComputers)
        val computers = places(from.computers) { inComputersUpdatesOf(it) }
        val whatsNew = all.sentences.inSentencesSentence(from.whatsNew)
        val newIt = places(from.new) { inComputersNewPart(it) }
        FlatInComputersUpdatesPage.startInComputersUpdatesPage(to)
        FlatInComputersUpdatesPage.addTitle(to, title)
        FlatInComputersUpdatesPage.addYourComputers(to, yourComputers)
        FlatInComputersUpdatesPage.addComputers(to, computers)
        FlatInComputersUpdatesPage.addWhatsNew(to, whatsNew)
        FlatInComputersUpdatesPage.addNewIt(to, newIt)
        return FlatInComputersUpdatesPage.endInComputersUpdatesPage(to)
    }

    fun inComputersUpdatesOf(from: UpdatesOfOfComputers): Int {
        val computer = text(from.computer.text)
        val end = from.end?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val below = from.below?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val served = from.served?.let { inComputersServed(it) } ?: 0
        FlatInComputersUpdatesOf.startInComputersUpdatesOf(to)
        FlatInComputersUpdatesOf.addComputer(to, computer)
        FlatInComputersUpdatesOf.addEnd(to, end)
        FlatInComputersUpdatesOf.addBelow(to, below)
        FlatInComputersUpdatesOf.addServed(to, served)
        FlatInComputersUpdatesOf.addIsAway(to, from.isAway)
        return FlatInComputersUpdatesOf.endInComputersUpdatesOf(to)
    }

    fun inComputersNewPart(from: NewPartOfComputers): Int {
        val part = text(from.part)
        val name = text(from.name)
        val versions = all.sentences.inSentencesSentence(from.versions)
        val comesWith = from.comesWith?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val opened = from.opened?.let { inComputersOpened(it) } ?: 0
        FlatInComputersNewPart.startInComputersNewPart(to)
        FlatInComputersNewPart.addPart(to, part)
        FlatInComputersNewPart.addName(to, name)
        FlatInComputersNewPart.addVersions(to, versions)
        FlatInComputersNewPart.addComesWith(to, comesWith)
        FlatInComputersNewPart.addOpens(to, from.opens)
        FlatInComputersNewPart.addOpened(to, opened)
        return FlatInComputersNewPart.endInComputersNewPart(to)
    }

    fun inComputersOpened(from: OpenedOfComputers): Int {
        val notes = places(from.notes) { inComputersVersionNotes(it) }
        val older = from.older?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val comesWith = from.comesWith?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val others = from.others?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInComputersOpened.startInComputersOpened(to)
        FlatInComputersOpened.addIsAwaited(to, from.isAwaited)
        FlatInComputersOpened.addNotes(to, notes)
        FlatInComputersOpened.addOlder(to, older)
        FlatInComputersOpened.addComesWith(to, comesWith)
        FlatInComputersOpened.addOthers(to, others)
        return FlatInComputersOpened.endInComputersOpened(to)
    }

    fun inComputersVersionNotes(from: VersionNotesOfComputers): Int {
        val version = text(from.version)
        val words = all.words.inWordsWritten(from.words)
        FlatInComputersVersionNotes.startInComputersVersionNotes(to)
        FlatInComputersVersionNotes.addVersion(to, version)
        FlatInComputersVersionNotes.addWords(to, words)
        return FlatInComputersVersionNotes.endInComputersVersionNotes(to)
    }
}
