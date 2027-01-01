// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InPanelApart as FlatInPanelApart
import io.cortexkit.alfonso.bridge.flat.InPanelBelow as FlatInPanelBelow
import io.cortexkit.alfonso.bridge.flat.InPanelBelowVariant as FlatInPanelBelowVariant
import io.cortexkit.alfonso.bridge.flat.InPanelChangeButton as FlatInPanelChangeButton
import io.cortexkit.alfonso.bridge.flat.InPanelChangeLine as FlatInPanelChangeLine
import io.cortexkit.alfonso.bridge.flat.InPanelChangeRow as FlatInPanelChangeRow
import io.cortexkit.alfonso.bridge.flat.InPanelChangeSheet as FlatInPanelChangeSheet
import io.cortexkit.alfonso.bridge.flat.InPanelEffortChip as FlatInPanelEffortChip
import io.cortexkit.alfonso.bridge.flat.InPanelEmpty as FlatInPanelEmpty
import io.cortexkit.alfonso.bridge.flat.InPanelLine as FlatInPanelLine
import io.cortexkit.alfonso.bridge.flat.InPanelLineVariant as FlatInPanelLineVariant
import io.cortexkit.alfonso.bridge.flat.InPanelList as FlatInPanelList
import io.cortexkit.alfonso.bridge.flat.InPanelListIs as FlatInPanelListIs
import io.cortexkit.alfonso.bridge.flat.InPanelListIsVariant as FlatInPanelListIsVariant
import io.cortexkit.alfonso.bridge.flat.InPanelNotChanged as FlatInPanelNotChanged
import io.cortexkit.alfonso.bridge.flat.InPanelNotChangedVariant as FlatInPanelNotChangedVariant
import io.cortexkit.alfonso.bridge.flat.InPanelPage as FlatInPanelPage
import io.cortexkit.alfonso.bridge.flat.InPanelProvider as FlatInPanelProvider
import io.cortexkit.alfonso.bridge.flat.InPanelRow as FlatInPanelRow
import io.cortexkit.alfonso.bridge.flat.InPanelShown as FlatInPanelShown
import io.cortexkit.alfonso.bridge.flat.InPanelSpeed as FlatInPanelSpeed
import io.cortexkit.alfonso.bridge.flat.InPanelSpeedChip as FlatInPanelSpeedChip
import io.cortexkit.alfonso.bridge.flat.InPanelSpeedVariant as FlatInPanelSpeedVariant
import io.cortexkit.alfonso.bridge.flat.InPanelStandsIn as FlatInPanelStandsIn
import io.cortexkit.alfonso.bridge.panel.Apart as ApartOfPanel
import io.cortexkit.alfonso.bridge.panel.Below as BelowOfPanel
import io.cortexkit.alfonso.bridge.panel.ChangeButton as ChangeButtonOfPanel
import io.cortexkit.alfonso.bridge.panel.ChangeLine as ChangeLineOfPanel
import io.cortexkit.alfonso.bridge.panel.ChangeRow as ChangeRowOfPanel
import io.cortexkit.alfonso.bridge.panel.ChangeSheet as ChangeSheetOfPanel
import io.cortexkit.alfonso.bridge.panel.EffortChip as EffortChipOfPanel
import io.cortexkit.alfonso.bridge.panel.Empty as EmptyOfPanel
import io.cortexkit.alfonso.bridge.panel.Line as LineOfPanel
import io.cortexkit.alfonso.bridge.panel.List as ListOfPanel
import io.cortexkit.alfonso.bridge.panel.ListIs as ListIsOfPanel
import io.cortexkit.alfonso.bridge.panel.NotChanged as NotChangedOfPanel
import io.cortexkit.alfonso.bridge.panel.Page as PageOfPanel
import io.cortexkit.alfonso.bridge.panel.Provider as ProviderOfPanel
import io.cortexkit.alfonso.bridge.panel.Row as RowOfPanel
import io.cortexkit.alfonso.bridge.panel.Shown as ShownOfPanel
import io.cortexkit.alfonso.bridge.panel.Speed as SpeedOfPanel
import io.cortexkit.alfonso.bridge.panel.SpeedChip as SpeedChipOfPanel
import io.cortexkit.alfonso.bridge.panel.StandsIn as StandsInOfPanel

/** Each function puts one value into the buffer and returns its place there. */
internal class PanelDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inPanelPage(from: PageOfPanel): Int {
        val line = inPanelLine(from.line)
        val standsIn = from.standsIn?.let { inPanelStandsIn(it) } ?: 0
        val below = inPanelBelow(from.below)
        val change = from.change?.let { inPanelChangeRow(it) } ?: 0
        val sheet = from.sheet?.let { inPanelChangeSheet(it) } ?: 0
        val list = inPanelList(from.list)
        FlatInPanelPage.startInPanelPage(to)
        FlatInPanelPage.addLine(to, line)
        FlatInPanelPage.addStandsIn(to, standsIn)
        FlatInPanelPage.addBelow(to, below)
        FlatInPanelPage.addChange(to, change)
        FlatInPanelPage.addSheet(to, sheet)
        FlatInPanelPage.addList(to, list)
        FlatInPanelPage.addIsCurrent(to, from.isCurrent)
        return FlatInPanelPage.endInPanelPage(to)
    }

    fun inPanelLine(from: LineOfPanel): Int = when (from) {
        LineOfPanel.NotKnown -> {
            FlatInPanelLine.startInPanelLine(to)
            FlatInPanelLine.addVariant(to, FlatInPanelLineVariant.NotKnown)
            FlatInPanelLine.endInPanelLine(to)
        }
        is LineOfPanel.Fixed -> {
            val shown = from.shown?.let { inPanelShown(it) } ?: 0
            FlatInPanelLine.startInPanelLine(to)
            FlatInPanelLine.addVariant(to, FlatInPanelLineVariant.Fixed)
            FlatInPanelLine.addShown(to, shown)
            FlatInPanelLine.endInPanelLine(to)
        }
        is LineOfPanel.Chosen -> {
            val chosenShown = inPanelShown(from.shown)
            FlatInPanelLine.startInPanelLine(to)
            FlatInPanelLine.addVariant(to, FlatInPanelLineVariant.Chosen)
            FlatInPanelLine.addChosenShown(to, chosenShown)
            FlatInPanelLine.endInPanelLine(to)
        }
    }

    fun inPanelShown(from: ShownOfPanel): Int {
        val provider = text(from.provider)
        val model = text(from.model)
        val name = text(from.name)
        val effort = from.effort?.let { text(it) } ?: 0
        val speed = from.speed?.let { inPanelSpeed(it) } ?: 0
        FlatInPanelShown.startInPanelShown(to)
        FlatInPanelShown.addProvider(to, provider)
        FlatInPanelShown.addModel(to, model)
        FlatInPanelShown.addName(to, name)
        FlatInPanelShown.addEffort(to, effort)
        FlatInPanelShown.addSpeed(to, speed)
        return FlatInPanelShown.endInPanelShown(to)
    }

    fun inPanelSpeed(from: SpeedOfPanel): Int = when (from) {
        SpeedOfPanel.Standard -> {
            FlatInPanelSpeed.startInPanelSpeed(to)
            FlatInPanelSpeed.addVariant(to, FlatInPanelSpeedVariant.Standard)
            FlatInPanelSpeed.endInPanelSpeed(to)
        }
        SpeedOfPanel.Fast -> {
            FlatInPanelSpeed.startInPanelSpeed(to)
            FlatInPanelSpeed.addVariant(to, FlatInPanelSpeedVariant.Fast)
            FlatInPanelSpeed.endInPanelSpeed(to)
        }
        SpeedOfPanel.Ultrafast -> {
            FlatInPanelSpeed.startInPanelSpeed(to)
            FlatInPanelSpeed.addVariant(to, FlatInPanelSpeedVariant.Ultrafast)
            FlatInPanelSpeed.endInPanelSpeed(to)
        }
        is SpeedOfPanel.Other -> {
            val word = text(from.word)
            val name = text(from.name)
            FlatInPanelSpeed.startInPanelSpeed(to)
            FlatInPanelSpeed.addVariant(to, FlatInPanelSpeedVariant.Other)
            FlatInPanelSpeed.addWord(to, word)
            FlatInPanelSpeed.addName(to, name)
            FlatInPanelSpeed.endInPanelSpeed(to)
        }
    }

    fun inPanelStandsIn(from: StandsInOfPanel): Int {
        val requested = text(from.requested)
        val answered = text(from.answered)
        FlatInPanelStandsIn.startInPanelStandsIn(to)
        FlatInPanelStandsIn.addRequested(to, requested)
        FlatInPanelStandsIn.addAnswered(to, answered)
        return FlatInPanelStandsIn.endInPanelStandsIn(to)
    }

    fun inPanelBelow(from: BelowOfPanel): Int = when (from) {
        BelowOfPanel.Nothing -> {
            FlatInPanelBelow.startInPanelBelow(to)
            FlatInPanelBelow.addVariant(to, FlatInPanelBelowVariant.Nothing)
            FlatInPanelBelow.endInPanelBelow(to)
        }
        BelowOfPanel.Room -> {
            FlatInPanelBelow.startInPanelBelow(to)
            FlatInPanelBelow.addVariant(to, FlatInPanelBelowVariant.Room)
            FlatInPanelBelow.endInPanelBelow(to)
        }
        BelowOfPanel.Changing -> {
            FlatInPanelBelow.startInPanelBelow(to)
            FlatInPanelBelow.addVariant(to, FlatInPanelBelowVariant.Changing)
            FlatInPanelBelow.endInPanelBelow(to)
        }
        BelowOfPanel.Checking -> {
            FlatInPanelBelow.startInPanelBelow(to)
            FlatInPanelBelow.addVariant(to, FlatInPanelBelowVariant.Checking)
            FlatInPanelBelow.endInPanelBelow(to)
        }
        is BelowOfPanel.NotChanged -> {
            val why = inPanelNotChanged(from.why)
            FlatInPanelBelow.startInPanelBelow(to)
            FlatInPanelBelow.addVariant(to, FlatInPanelBelowVariant.NotChanged)
            FlatInPanelBelow.addWhy(to, why)
            FlatInPanelBelow.endInPanelBelow(to)
        }
        BelowOfPanel.FromTheNextMessage -> {
            FlatInPanelBelow.startInPanelBelow(to)
            FlatInPanelBelow.addVariant(to, FlatInPanelBelowVariant.FromTheNextMessage)
            FlatInPanelBelow.endInPanelBelow(to)
        }
        is BelowOfPanel.Apart -> {
            val apart = inPanelApart(from.apart)
            FlatInPanelBelow.startInPanelBelow(to)
            FlatInPanelBelow.addVariant(to, FlatInPanelBelowVariant.Apart)
            FlatInPanelBelow.addApart(to, apart)
            FlatInPanelBelow.endInPanelBelow(to)
        }
    }

    fun inPanelNotChanged(from: NotChangedOfPanel): Int = when (from) {
        NotChangedOfPanel.NotFromThePhone -> {
            FlatInPanelNotChanged.startInPanelNotChanged(to)
            FlatInPanelNotChanged.addVariant(to, FlatInPanelNotChangedVariant.NotFromThePhone)
            FlatInPanelNotChanged.endInPanelNotChanged(to)
        }
        NotChangedOfPanel.NotYet -> {
            FlatInPanelNotChanged.startInPanelNotChanged(to)
            FlatInPanelNotChanged.addVariant(to, FlatInPanelNotChangedVariant.NotYet)
            FlatInPanelNotChanged.endInPanelNotChanged(to)
        }
        NotChangedOfPanel.HasANewChat -> {
            FlatInPanelNotChanged.startInPanelNotChanged(to)
            FlatInPanelNotChanged.addVariant(to, FlatInPanelNotChangedVariant.HasANewChat)
            FlatInPanelNotChanged.endInPanelNotChanged(to)
        }
        NotChangedOfPanel.NoSuchSpeed -> {
            FlatInPanelNotChanged.startInPanelNotChanged(to)
            FlatInPanelNotChanged.addVariant(to, FlatInPanelNotChangedVariant.NoSuchSpeed)
            FlatInPanelNotChanged.endInPanelNotChanged(to)
        }
        NotChangedOfPanel.NoSuchModel -> {
            FlatInPanelNotChanged.startInPanelNotChanged(to)
            FlatInPanelNotChanged.addVariant(to, FlatInPanelNotChangedVariant.NoSuchModel)
            FlatInPanelNotChanged.endInPanelNotChanged(to)
        }
        NotChangedOfPanel.Moves -> {
            FlatInPanelNotChanged.startInPanelNotChanged(to)
            FlatInPanelNotChanged.addVariant(to, FlatInPanelNotChangedVariant.Moves)
            FlatInPanelNotChanged.endInPanelNotChanged(to)
        }
        NotChangedOfPanel.HasMoved -> {
            FlatInPanelNotChanged.startInPanelNotChanged(to)
            FlatInPanelNotChanged.addVariant(to, FlatInPanelNotChangedVariant.HasMoved)
            FlatInPanelNotChanged.endInPanelNotChanged(to)
        }
        NotChangedOfPanel.Refused -> {
            FlatInPanelNotChanged.startInPanelNotChanged(to)
            FlatInPanelNotChanged.addVariant(to, FlatInPanelNotChangedVariant.Refused)
            FlatInPanelNotChanged.endInPanelNotChanged(to)
        }
        NotChangedOfPanel.NotSent -> {
            FlatInPanelNotChanged.startInPanelNotChanged(to)
            FlatInPanelNotChanged.addVariant(to, FlatInPanelNotChangedVariant.NotSent)
            FlatInPanelNotChanged.endInPanelNotChanged(to)
        }
        is NotChangedOfPanel.Storage -> {
            FlatInPanelNotChanged.startInPanelNotChanged(to)
            FlatInPanelNotChanged.addVariant(to, FlatInPanelNotChangedVariant.Storage)
            FlatInPanelNotChanged.addIsFull(to, from.isFull)
            FlatInPanelNotChanged.endInPanelNotChanged(to)
        }
        NotChangedOfPanel.NotKnown -> {
            FlatInPanelNotChanged.startInPanelNotChanged(to)
            FlatInPanelNotChanged.addVariant(to, FlatInPanelNotChangedVariant.NotKnown)
            FlatInPanelNotChanged.endInPanelNotChanged(to)
        }
    }

    fun inPanelApart(from: ApartOfPanel): Int {
        val provider = from.provider?.let { inPanelProvider(it) } ?: 0
        FlatInPanelApart.startInPanelApart(to)
        FlatInPanelApart.addProvider(to, provider)
        FlatInPanelApart.addPerToken(to, from.perToken)
        return FlatInPanelApart.endInPanelApart(to)
    }

    fun inPanelProvider(from: ProviderOfPanel): Int {
        val id = text(from.id)
        val name = text(from.name)
        FlatInPanelProvider.startInPanelProvider(to)
        FlatInPanelProvider.addId(to, id)
        FlatInPanelProvider.addName(to, name)
        FlatInPanelProvider.addIsNamed(to, from.isNamed)
        return FlatInPanelProvider.endInPanelProvider(to)
    }

    fun inPanelChangeRow(from: ChangeRowOfPanel): Int {
        val text = all.sentences.inSentencesSentence(from.text)
        val keep = all.sentences.inSentencesSentence(from.keep)
        FlatInPanelChangeRow.startInPanelChangeRow(to)
        FlatInPanelChangeRow.addSeen(to, from.seen.number)
        FlatInPanelChangeRow.addText(to, text)
        FlatInPanelChangeRow.addProblem(to, from.problem)
        FlatInPanelChangeRow.addKeep(to, keep)
        return FlatInPanelChangeRow.endInPanelChangeRow(to)
    }

    fun inPanelChangeSheet(from: ChangeSheetOfPanel): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val lines = places(from.lines) { inPanelChangeLine(it) }
        val buttons = places(from.buttons) { inPanelChangeButton(it) }
        FlatInPanelChangeSheet.startInPanelChangeSheet(to)
        FlatInPanelChangeSheet.addSeen(to, from.seen.number)
        FlatInPanelChangeSheet.addTitle(to, title)
        FlatInPanelChangeSheet.addLines(to, lines)
        FlatInPanelChangeSheet.addButtons(to, buttons)
        return FlatInPanelChangeSheet.endInPanelChangeSheet(to)
    }

    fun inPanelChangeLine(from: ChangeLineOfPanel): Int {
        val says = all.sentences.inSentencesSentence(from.says)
        FlatInPanelChangeLine.startInPanelChangeLine(to)
        FlatInPanelChangeLine.addSays(to, says)
        FlatInPanelChangeLine.addKind(to, from.kind.ordinal)
        return FlatInPanelChangeLine.endInPanelChangeLine(to)
    }

    fun inPanelChangeButton(from: ChangeButtonOfPanel): Int {
        val id = text(from.id)
        val title = all.sentences.inSentencesSentence(from.title)
        val below = places(from.below) { all.sentences.inSentencesSentence(it) }
        FlatInPanelChangeButton.startInPanelChangeButton(to)
        FlatInPanelChangeButton.addId(to, id)
        FlatInPanelChangeButton.addTitle(to, title)
        FlatInPanelChangeButton.addBelow(to, below)
        FlatInPanelChangeButton.addFilled(to, from.filled)
        return FlatInPanelChangeButton.endInPanelChangeButton(to)
    }

    fun inPanelList(from: ListOfPanel): Int {
        val isIt = inPanelListIs(from.`is`)
        val rows = places(from.rows) { inPanelRow(it) }
        FlatInPanelList.startInPanelList(to)
        FlatInPanelList.addIsOpen(to, from.isOpen)
        FlatInPanelList.addIsIt(to, isIt)
        FlatInPanelList.addRows(to, rows)
        return FlatInPanelList.endInPanelList(to)
    }

    fun inPanelListIs(from: ListIsOfPanel): Int = when (from) {
        ListIsOfPanel.Reading -> {
            FlatInPanelListIs.startInPanelListIs(to)
            FlatInPanelListIs.addVariant(to, FlatInPanelListIsVariant.Reading)
            FlatInPanelListIs.endInPanelListIs(to)
        }
        ListIsOfPanel.Failed -> {
            FlatInPanelListIs.startInPanelListIs(to)
            FlatInPanelListIs.addVariant(to, FlatInPanelListIsVariant.Failed)
            FlatInPanelListIs.endInPanelListIs(to)
        }
        is ListIsOfPanel.NothingToChoose -> {
            val empty = from.empty?.let { inPanelEmpty(it) } ?: 0
            FlatInPanelListIs.startInPanelListIs(to)
            FlatInPanelListIs.addVariant(to, FlatInPanelListIsVariant.NothingToChoose)
            FlatInPanelListIs.addEmpty(to, empty)
            FlatInPanelListIs.endInPanelListIs(to)
        }
        is ListIsOfPanel.NothingFound -> {
            val search = text(from.search)
            FlatInPanelListIs.startInPanelListIs(to)
            FlatInPanelListIs.addVariant(to, FlatInPanelListIsVariant.NothingFound)
            FlatInPanelListIs.addSearch(to, search)
            FlatInPanelListIs.endInPanelListIs(to)
        }
        ListIsOfPanel.Here -> {
            FlatInPanelListIs.startInPanelListIs(to)
            FlatInPanelListIs.addVariant(to, FlatInPanelListIsVariant.Here)
            FlatInPanelListIs.endInPanelListIs(to)
        }
    }

    fun inPanelEmpty(from: EmptyOfPanel): Int {
        val why = all.programs.inProgramsModelsWhy(from.why)
        val program = text(from.program)
        FlatInPanelEmpty.startInPanelEmpty(to)
        FlatInPanelEmpty.addWhy(to, why)
        FlatInPanelEmpty.addProgram(to, program)
        return FlatInPanelEmpty.endInPanelEmpty(to)
    }

    fun inPanelRow(from: RowOfPanel): Int {
        val provider = text(from.provider)
        val model = text(from.model)
        val name = text(from.name)
        val apart = from.apart?.let { inPanelApart(it) } ?: 0
        val efforts = places(from.efforts) { inPanelEffortChip(it) }
        val speeds = places(from.speeds) { inPanelSpeedChip(it) }
        FlatInPanelRow.startInPanelRow(to)
        FlatInPanelRow.addProvider(to, provider)
        FlatInPanelRow.addModel(to, model)
        FlatInPanelRow.addName(to, name)
        FlatInPanelRow.addApart(to, apart)
        FlatInPanelRow.addIsCurrent(to, from.isCurrent)
        FlatInPanelRow.addEfforts(to, efforts)
        FlatInPanelRow.addSpeeds(to, speeds)
        return FlatInPanelRow.endInPanelRow(to)
    }

    fun inPanelEffortChip(from: EffortChipOfPanel): Int {
        val effort = text(from.effort)
        FlatInPanelEffortChip.startInPanelEffortChip(to)
        FlatInPanelEffortChip.addEffort(to, effort)
        FlatInPanelEffortChip.addIsDefault(to, from.isDefault)
        FlatInPanelEffortChip.addIsChosen(to, from.isChosen)
        return FlatInPanelEffortChip.endInPanelEffortChip(to)
    }

    fun inPanelSpeedChip(from: SpeedChipOfPanel): Int {
        val speed = inPanelSpeed(from.speed)
        FlatInPanelSpeedChip.startInPanelSpeedChip(to)
        FlatInPanelSpeedChip.addSpeed(to, speed)
        FlatInPanelSpeedChip.addIsChosen(to, from.isChosen)
        return FlatInPanelSpeedChip.endInPanelSpeedChip(to)
    }
}
