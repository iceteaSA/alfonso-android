// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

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
import io.cortexkit.alfonso.bridge.flat.InProgramsModelsWhy as FlatInProgramsModelsWhy
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.panel.Apart as ApartOfPanel
import io.cortexkit.alfonso.bridge.panel.Below as BelowOfPanel
import io.cortexkit.alfonso.bridge.panel.ChangeButton as ChangeButtonOfPanel
import io.cortexkit.alfonso.bridge.panel.ChangeLine as ChangeLineOfPanel
import io.cortexkit.alfonso.bridge.panel.ChangeLineKind as ChangeLineKindOfPanel
import io.cortexkit.alfonso.bridge.panel.ChangeRow as ChangeRowOfPanel
import io.cortexkit.alfonso.bridge.panel.ChangeSheet as ChangeSheetOfPanel
import io.cortexkit.alfonso.bridge.panel.DecisionId as DecisionIdOfPanel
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

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class PanelReader(private val all: DownReader) {
    private val inPanelApartProvider = FlatInPanelProvider()
    private val inPanelBelowApartApart = FlatInPanelApart()
    private val inPanelBelowNotChangedWhy = FlatInPanelNotChanged()
    private val inPanelChangeButtonBelow = FlatInSentencesSentence()
    private val inPanelChangeButtonTitle = FlatInSentencesSentence()
    private val inPanelChangeLineSays = FlatInSentencesSentence()
    private val inPanelChangeRowKeep = FlatInSentencesSentence()
    private val inPanelChangeRowText = FlatInSentencesSentence()
    private val inPanelChangeSheetButtons = FlatInPanelChangeButton()
    private val inPanelChangeSheetLines = FlatInPanelChangeLine()
    private val inPanelChangeSheetTitle = FlatInSentencesSentence()
    private val inPanelEmptyWhy = FlatInProgramsModelsWhy()
    private val inPanelLineChosenChosenShown = FlatInPanelShown()
    private val inPanelLineFixedShown = FlatInPanelShown()
    private val inPanelListIsIt = FlatInPanelListIs()
    private val inPanelListIsNothingToChooseEmpty = FlatInPanelEmpty()
    private val inPanelListRows = FlatInPanelRow()
    private val inPanelPageBelow = FlatInPanelBelow()
    private val inPanelPageChange = FlatInPanelChangeRow()
    private val inPanelPageLine = FlatInPanelLine()
    private val inPanelPageList = FlatInPanelList()
    private val inPanelPageSheet = FlatInPanelChangeSheet()
    private val inPanelPageStandsIn = FlatInPanelStandsIn()
    private val inPanelRowApart = FlatInPanelApart()
    private val inPanelRowEfforts = FlatInPanelEffortChip()
    private val inPanelRowSpeeds = FlatInPanelSpeedChip()
    private val inPanelShownSpeed = FlatInPanelSpeed()
    private val inPanelSpeedChipSpeed = FlatInPanelSpeed()

    fun inPanelPage(from: FlatInPanelPage, last: PageOfPanel? = null): PageOfPanel = PageOfPanel(
        line = inPanelLine(from.line(inPanelPageLine)),
        standsIn = from.standsIn(inPanelPageStandsIn)?.let { inPanelStandsIn(it) },
        below = inPanelBelow(from.below(inPanelPageBelow)),
        change = from.change(inPanelPageChange)?.let { inPanelChangeRow(it) },
        sheet = from.sheet(inPanelPageSheet)?.let { inPanelChangeSheet(it) },
        list = inPanelList(from.list(inPanelPageList), last?.list),
        isCurrent = from.isCurrent(),
    )

    fun inPanelLine(from: FlatInPanelLine): LineOfPanel = when (val variant = from.variant()) {
        FlatInPanelLineVariant.NotKnown -> LineOfPanel.NotKnown
        FlatInPanelLineVariant.Fixed -> LineOfPanel.Fixed(shown = from.shown(inPanelLineFixedShown)?.let { inPanelShown(it) })
        FlatInPanelLineVariant.Chosen -> LineOfPanel.Chosen(shown = inPanelShown(from.chosenShown(inPanelLineChosenChosenShown)))
        else -> throw BadBytes("LineOfPanel $variant")
    }

    fun inPanelShown(from: FlatInPanelShown): ShownOfPanel = ShownOfPanel(
        provider = from.provider(),
        model = from.model(),
        name = from.name(),
        effort = from.effort(),
        speed = from.speed(inPanelShownSpeed)?.let { inPanelSpeed(it) },
    )

    fun inPanelSpeed(from: FlatInPanelSpeed): SpeedOfPanel = when (val variant = from.variant()) {
        FlatInPanelSpeedVariant.Standard -> SpeedOfPanel.Standard
        FlatInPanelSpeedVariant.Fast -> SpeedOfPanel.Fast
        FlatInPanelSpeedVariant.Ultrafast -> SpeedOfPanel.Ultrafast
        FlatInPanelSpeedVariant.Other -> SpeedOfPanel.Other(word = from.word(), name = from.name())
        else -> throw BadBytes("SpeedOfPanel $variant")
    }

    fun inPanelStandsIn(from: FlatInPanelStandsIn): StandsInOfPanel = StandsInOfPanel(
        requested = from.requested(),
        answered = from.answered(),
    )

    fun inPanelBelow(from: FlatInPanelBelow): BelowOfPanel = when (val variant = from.variant()) {
        FlatInPanelBelowVariant.Nothing -> BelowOfPanel.Nothing
        FlatInPanelBelowVariant.Room -> BelowOfPanel.Room
        FlatInPanelBelowVariant.Changing -> BelowOfPanel.Changing
        FlatInPanelBelowVariant.Checking -> BelowOfPanel.Checking
        FlatInPanelBelowVariant.NotChanged -> BelowOfPanel.NotChanged(why = inPanelNotChanged(from.why(inPanelBelowNotChangedWhy)))
        FlatInPanelBelowVariant.FromTheNextMessage -> BelowOfPanel.FromTheNextMessage
        FlatInPanelBelowVariant.Apart -> BelowOfPanel.Apart(apart = inPanelApart(from.apart(inPanelBelowApartApart)))
        else -> throw BadBytes("BelowOfPanel $variant")
    }

    fun inPanelNotChanged(from: FlatInPanelNotChanged): NotChangedOfPanel = when (val variant = from.variant()) {
        FlatInPanelNotChangedVariant.NotFromThePhone -> NotChangedOfPanel.NotFromThePhone
        FlatInPanelNotChangedVariant.NotYet -> NotChangedOfPanel.NotYet
        FlatInPanelNotChangedVariant.HasANewChat -> NotChangedOfPanel.HasANewChat
        FlatInPanelNotChangedVariant.NoSuchSpeed -> NotChangedOfPanel.NoSuchSpeed
        FlatInPanelNotChangedVariant.NoSuchModel -> NotChangedOfPanel.NoSuchModel
        FlatInPanelNotChangedVariant.Moves -> NotChangedOfPanel.Moves
        FlatInPanelNotChangedVariant.HasMoved -> NotChangedOfPanel.HasMoved
        FlatInPanelNotChangedVariant.Refused -> NotChangedOfPanel.Refused
        FlatInPanelNotChangedVariant.NotSent -> NotChangedOfPanel.NotSent
        FlatInPanelNotChangedVariant.Storage -> NotChangedOfPanel.Storage(isFull = from.isFull())
        FlatInPanelNotChangedVariant.NotKnown -> NotChangedOfPanel.NotKnown
        else -> throw BadBytes("NotChangedOfPanel $variant")
    }

    fun inPanelApart(from: FlatInPanelApart): ApartOfPanel = ApartOfPanel(
        provider = from.provider(inPanelApartProvider)?.let { inPanelProvider(it) },
        perToken = from.perToken(),
    )

    fun inPanelProvider(from: FlatInPanelProvider): ProviderOfPanel = ProviderOfPanel(
        id = from.id(),
        name = from.name(),
        isNamed = from.isNamed(),
    )

    fun inPanelChangeRow(from: FlatInPanelChangeRow): ChangeRowOfPanel = ChangeRowOfPanel(
        seen = DecisionIdOfPanel(from.seen()),
        text = all.sentences.inSentencesSentence(from.text(inPanelChangeRowText)),
        problem = from.problem(),
        keep = all.sentences.inSentencesSentence(from.keep(inPanelChangeRowKeep)),
    )

    fun inPanelChangeSheet(from: FlatInPanelChangeSheet): ChangeSheetOfPanel = ChangeSheetOfPanel(
        seen = DecisionIdOfPanel(from.seen()),
        title = all.sentences.inSentencesSentence(from.title(inPanelChangeSheetTitle)),
        lines = list(from.linesLength()) { inPanelChangeLine(from.lines(inPanelChangeSheetLines, it)) },
        buttons = list(from.buttonsLength()) { inPanelChangeButton(from.buttons(inPanelChangeSheetButtons, it)) },
    )

    fun inPanelChangeLine(from: FlatInPanelChangeLine): ChangeLineOfPanel = ChangeLineOfPanel(
        says = all.sentences.inSentencesSentence(from.says(inPanelChangeLineSays)),
        kind = inPanelChangeLineKind(from.kind()),
    )

    fun inPanelChangeLineKind(number: Int): ChangeLineKindOfPanel = ChangeLineKindOfPanel.entries[number]

    fun inPanelChangeButton(from: FlatInPanelChangeButton): ChangeButtonOfPanel = ChangeButtonOfPanel(
        id = from.id(),
        title = all.sentences.inSentencesSentence(from.title(inPanelChangeButtonTitle)),
        below = list(from.belowLength()) { all.sentences.inSentencesSentence(from.below(inPanelChangeButtonBelow, it)) },
        filled = from.filled(),
    )

    fun inPanelList(from: FlatInPanelList, last: ListOfPanel? = null): ListOfPanel = ListOfPanel(
        isOpen = from.isOpen(),
        `is` = inPanelListIs(from.isIt(inPanelListIsIt)),
        rows = if (from.rowsSame()) before(last).rows else list(from.rowsLength()) { inPanelRow(from.rows(inPanelListRows, it)) },
    )

    fun inPanelListIs(from: FlatInPanelListIs): ListIsOfPanel = when (val variant = from.variant()) {
        FlatInPanelListIsVariant.Reading -> ListIsOfPanel.Reading
        FlatInPanelListIsVariant.Failed -> ListIsOfPanel.Failed
        FlatInPanelListIsVariant.NothingToChoose -> ListIsOfPanel.NothingToChoose(
            empty = from.empty(inPanelListIsNothingToChooseEmpty)?.let { inPanelEmpty(it) },
        )
        FlatInPanelListIsVariant.NothingFound -> ListIsOfPanel.NothingFound(search = from.search())
        FlatInPanelListIsVariant.Here -> ListIsOfPanel.Here
        else -> throw BadBytes("ListIsOfPanel $variant")
    }

    fun inPanelEmpty(from: FlatInPanelEmpty): EmptyOfPanel = EmptyOfPanel(
        why = all.programs.inProgramsModelsWhy(from.why(inPanelEmptyWhy)),
        program = from.program(),
    )

    fun inPanelRow(from: FlatInPanelRow): RowOfPanel = RowOfPanel(
        provider = from.provider(),
        model = from.model(),
        name = from.name(),
        apart = from.apart(inPanelRowApart)?.let { inPanelApart(it) },
        isCurrent = from.isCurrent(),
        efforts = list(from.effortsLength()) { inPanelEffortChip(from.efforts(inPanelRowEfforts, it)) },
        speeds = list(from.speedsLength()) { inPanelSpeedChip(from.speeds(inPanelRowSpeeds, it)) },
    )

    fun inPanelEffortChip(from: FlatInPanelEffortChip): EffortChipOfPanel = EffortChipOfPanel(
        effort = from.effort(),
        isDefault = from.isDefault(),
        isChosen = from.isChosen(),
    )

    fun inPanelSpeedChip(from: FlatInPanelSpeedChip): SpeedChipOfPanel = SpeedChipOfPanel(
        speed = inPanelSpeed(from.speed(inPanelSpeedChipSpeed)),
        isChosen = from.isChosen(),
    )
}
