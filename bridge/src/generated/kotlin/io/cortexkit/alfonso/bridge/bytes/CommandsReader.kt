// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.commands.Card as CardOfCommands
import io.cortexkit.alfonso.bridge.commands.ChoiceOption as ChoiceOptionOfCommands
import io.cortexkit.alfonso.bridge.commands.CommandKey as CommandKeyOfCommands
import io.cortexkit.alfonso.bridge.commands.Doing as DoingOfCommands
import io.cortexkit.alfonso.bridge.commands.Ended as EndedOfCommands
import io.cortexkit.alfonso.bridge.commands.Fact as FactOfCommands
import io.cortexkit.alfonso.bridge.commands.FactKind as FactKindOfCommands
import io.cortexkit.alfonso.bridge.commands.Field as FieldOfCommands
import io.cortexkit.alfonso.bridge.commands.Figure as FigureOfCommands
import io.cortexkit.alfonso.bridge.commands.How as HowOfCommands
import io.cortexkit.alfonso.bridge.commands.HowPressed as HowPressedOfCommands
import io.cortexkit.alfonso.bridge.commands.ListRow as ListRowOfCommands
import io.cortexkit.alfonso.bridge.commands.Notice as NoticeOfCommands
import io.cortexkit.alfonso.bridge.commands.OpenRun as OpenRunOfCommands
import io.cortexkit.alfonso.bridge.commands.Opens as OpensOfCommands
import io.cortexkit.alfonso.bridge.commands.OpensKind as OpensKindOfCommands
import io.cortexkit.alfonso.bridge.commands.Page as PageOfCommands
import io.cortexkit.alfonso.bridge.commands.Preview as PreviewOfCommands
import io.cortexkit.alfonso.bridge.commands.PreviewId as PreviewIdOfCommands
import io.cortexkit.alfonso.bridge.commands.PreviewState as PreviewStateOfCommands
import io.cortexkit.alfonso.bridge.commands.Row as RowOfCommands
import io.cortexkit.alfonso.bridge.commands.RunButton as RunButtonOfCommands
import io.cortexkit.alfonso.bridge.commands.Shown as ShownOfCommands
import io.cortexkit.alfonso.bridge.commands.Summary as SummaryOfCommands
import io.cortexkit.alfonso.bridge.commands.SummaryStep as SummaryStepOfCommands
import io.cortexkit.alfonso.bridge.commands.Table as TableOfCommands
import io.cortexkit.alfonso.bridge.commands.TableRow as TableRowOfCommands
import io.cortexkit.alfonso.bridge.commands.Tone as ToneOfCommands
import io.cortexkit.alfonso.bridge.commands.WhyNothing as WhyNothingOfCommands
import io.cortexkit.alfonso.bridge.flat.InCommandsCard as FlatInCommandsCard
import io.cortexkit.alfonso.bridge.flat.InCommandsChoiceOption as FlatInCommandsChoiceOption
import io.cortexkit.alfonso.bridge.flat.InCommandsCommandKey as FlatInCommandsCommandKey
import io.cortexkit.alfonso.bridge.flat.InCommandsDoing as FlatInCommandsDoing
import io.cortexkit.alfonso.bridge.flat.InCommandsDoingVariant as FlatInCommandsDoingVariant
import io.cortexkit.alfonso.bridge.flat.InCommandsEnded as FlatInCommandsEnded
import io.cortexkit.alfonso.bridge.flat.InCommandsFact as FlatInCommandsFact
import io.cortexkit.alfonso.bridge.flat.InCommandsField as FlatInCommandsField
import io.cortexkit.alfonso.bridge.flat.InCommandsFieldVariant as FlatInCommandsFieldVariant
import io.cortexkit.alfonso.bridge.flat.InCommandsFigure as FlatInCommandsFigure
import io.cortexkit.alfonso.bridge.flat.InCommandsHow as FlatInCommandsHow
import io.cortexkit.alfonso.bridge.flat.InCommandsHowPressed as FlatInCommandsHowPressed
import io.cortexkit.alfonso.bridge.flat.InCommandsHowVariant as FlatInCommandsHowVariant
import io.cortexkit.alfonso.bridge.flat.InCommandsListRow as FlatInCommandsListRow
import io.cortexkit.alfonso.bridge.flat.InCommandsNotice as FlatInCommandsNotice
import io.cortexkit.alfonso.bridge.flat.InCommandsNoticeVariant as FlatInCommandsNoticeVariant
import io.cortexkit.alfonso.bridge.flat.InCommandsOpenRun as FlatInCommandsOpenRun
import io.cortexkit.alfonso.bridge.flat.InCommandsOpens as FlatInCommandsOpens
import io.cortexkit.alfonso.bridge.flat.InCommandsPage as FlatInCommandsPage
import io.cortexkit.alfonso.bridge.flat.InCommandsPreview as FlatInCommandsPreview
import io.cortexkit.alfonso.bridge.flat.InCommandsRow as FlatInCommandsRow
import io.cortexkit.alfonso.bridge.flat.InCommandsRunButton as FlatInCommandsRunButton
import io.cortexkit.alfonso.bridge.flat.InCommandsShown as FlatInCommandsShown
import io.cortexkit.alfonso.bridge.flat.InCommandsSummary as FlatInCommandsSummary
import io.cortexkit.alfonso.bridge.flat.InCommandsSummaryStep as FlatInCommandsSummaryStep
import io.cortexkit.alfonso.bridge.flat.InCommandsSummaryStepVariant as FlatInCommandsSummaryStepVariant
import io.cortexkit.alfonso.bridge.flat.InCommandsTable as FlatInCommandsTable
import io.cortexkit.alfonso.bridge.flat.InCommandsTableRow as FlatInCommandsTableRow
import io.cortexkit.alfonso.bridge.flat.InCommandsWhyNothing as FlatInCommandsWhyNothing
import io.cortexkit.alfonso.bridge.flat.InCommandsWhyNothingVariant as FlatInCommandsWhyNothingVariant

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class CommandsReader(private val all: DownReader) {
    private val inCommandsCardDoing = FlatInCommandsDoing()
    private val inCommandsCardKey = FlatInCommandsCommandKey()
    private val inCommandsCardNotice = FlatInCommandsNotice()
    private val inCommandsCardPreview = FlatInCommandsPreview()
    private val inCommandsCardRows = FlatInCommandsRow()
    private val inCommandsCardRun = FlatInCommandsRunButton()
    private val inCommandsDoingSummarizesSummary = FlatInCommandsSummary()
    private val inCommandsEndedFacts = FlatInCommandsFact()
    private val inCommandsEndedHow = FlatInCommandsHow()
    private val inCommandsEndedKey = FlatInCommandsCommandKey()
    private val inCommandsEndedOpens = FlatInCommandsOpens()
    private val inCommandsFieldChoiceOptions = FlatInCommandsChoiceOption()
    private val inCommandsFigureThen = FlatInCommandsFact()
    private val inCommandsHowNothingRanWhy = FlatInCommandsWhyNothing()
    private val inCommandsListRowKey = FlatInCommandsCommandKey()
    private val inCommandsNoticeNothingRanWhy = FlatInCommandsWhyNothing()
    private val inCommandsOpenRunKey = FlatInCommandsCommandKey()
    private val inCommandsPageCard = FlatInCommandsCard()
    private val inCommandsPageEnd = FlatInCommandsEnded()
    private val inCommandsPageList = FlatInCommandsListRow()
    private val inCommandsPageOpenRun = FlatInCommandsOpenRun()
    private val inCommandsPageSummary = FlatInCommandsSummary()
    private val inCommandsPreviewShown = FlatInCommandsShown()
    private val inCommandsRowField = FlatInCommandsField()
    private val inCommandsRunButtonPress = FlatInCommandsHowPressed()
    private val inCommandsShownFacts = FlatInCommandsFact()
    private val inCommandsShownFigure = FlatInCommandsFigure()
    private val inCommandsShownTable = FlatInCommandsTable()
    private val inCommandsSummaryStep = FlatInCommandsSummaryStep()
    private val inCommandsTableRowCells = FlatInCommandsFact()
    private val inCommandsTableRows = FlatInCommandsTableRow()

    fun inCommandsPage(from: FlatInCommandsPage): PageOfCommands = PageOfCommands(
        list = list(from.listLength()) { inCommandsListRow(from.list(inCommandsPageList, it)) },
        card = from.card(inCommandsPageCard)?.let { inCommandsCard(it) },
        end = from.end(inCommandsPageEnd)?.let { inCommandsEnded(it) },
        openRun = from.openRun(inCommandsPageOpenRun)?.let { inCommandsOpenRun(it) },
        summary = from.summary(inCommandsPageSummary)?.let { inCommandsSummary(it) },
    )

    fun inCommandsListRow(from: FlatInCommandsListRow): ListRowOfCommands = ListRowOfCommands(
        key = inCommandsCommandKey(from.key(inCommandsListRowKey)),
        title = from.title(),
        summary = from.summary(),
    )

    fun inCommandsCommandKey(from: FlatInCommandsCommandKey): CommandKeyOfCommands = CommandKeyOfCommands(
        service = from.service(),
        id = from.id(),
    )

    fun inCommandsCard(from: FlatInCommandsCard): CardOfCommands = CardOfCommands(
        key = inCommandsCommandKey(from.key(inCommandsCardKey)),
        title = from.title(),
        rows = list(from.rowsLength()) { inCommandsRow(from.rows(inCommandsCardRows, it)) },
        canBeChanged = from.canBeChanged(),
        preview = inCommandsPreview(from.preview(inCommandsCardPreview)),
        run = from.run(inCommandsCardRun)?.let { inCommandsRunButton(it) },
        doing = from.doing(inCommandsCardDoing)?.let { inCommandsDoing(it) },
        notice = from.notice(inCommandsCardNotice)?.let { inCommandsNotice(it) },
        joinsSummary = from.joinsSummary(),
        canBeDropped = from.canBeDropped(),
    )

    fun inCommandsRow(from: FlatInCommandsRow): RowOfCommands = RowOfCommands(
        key = from.key(),
        label = from.label(),
        field = inCommandsField(from.field(inCommandsRowField)),
        isNotTaken = from.isNotTaken(),
    )

    fun inCommandsField(from: FlatInCommandsField): FieldOfCommands = when (val variant = from.variant()) {
        FlatInCommandsFieldVariant.Text -> FieldOfCommands.Text(text = from.text())
        FlatInCommandsFieldVariant.Number -> FieldOfCommands.Number(text = from.text())
        FlatInCommandsFieldVariant.Fonso -> FieldOfCommands.Fonso(name = from.name())
        FlatInCommandsFieldVariant.Choice -> FieldOfCommands.Choice(
            options = list(from.optionsLength()) { inCommandsChoiceOption(from.options(inCommandsFieldChoiceOptions, it)) },
            chosen = from.chosen(),
        )
        FlatInCommandsFieldVariant.Switch -> FieldOfCommands.Switch(isOn = from.isOn())
        FlatInCommandsFieldVariant.Fixed -> FieldOfCommands.Fixed
        else -> throw BadBytes("FieldOfCommands $variant")
    }

    fun inCommandsChoiceOption(from: FlatInCommandsChoiceOption): ChoiceOptionOfCommands = ChoiceOptionOfCommands(
        value = from.value(),
        label = from.label(),
    )

    fun inCommandsPreview(from: FlatInCommandsPreview): PreviewOfCommands = PreviewOfCommands(
        state = inCommandsPreviewState(from.state()),
        shown = from.shown(inCommandsPreviewShown)?.let { inCommandsShown(it) },
    )

    fun inCommandsPreviewState(number: Int): PreviewStateOfCommands = PreviewStateOfCommands.entries[number]

    fun inCommandsShown(from: FlatInCommandsShown): ShownOfCommands = ShownOfCommands(
        id = PreviewIdOfCommands(from.id()),
        asked = from.asked(),
        isPossible = from.isPossible(),
        reason = from.reason(),
        effect = from.effect(),
        facts = list(from.factsLength()) { inCommandsFact(from.facts(inCommandsShownFacts, it)) },
        figure = from.figure(inCommandsShownFigure)?.let { inCommandsFigure(it) },
        table = from.table(inCommandsShownTable)?.let { inCommandsTable(it) },
    )

    fun inCommandsFact(from: FlatInCommandsFact): FactOfCommands = FactOfCommands(
        label = from.label(),
        text = from.text(),
        tone = inCommandsTone(from.tone()),
        kind = if (from.hasKind()) inCommandsFactKind(from.kind()) else null,
    )

    fun inCommandsTone(number: Int): ToneOfCommands = ToneOfCommands.entries[number]

    fun inCommandsFactKind(number: Int): FactKindOfCommands = FactKindOfCommands.entries[number]

    fun inCommandsFigure(from: FlatInCommandsFigure): FigureOfCommands = FigureOfCommands(
        then = inCommandsFact(from.then(inCommandsFigureThen)),
        was = from.was(),
    )

    fun inCommandsTable(from: FlatInCommandsTable): TableOfCommands = TableOfCommands(
        columns = list(from.columnsLength()) { from.columns(it) },
        rows = list(from.rowsLength()) { inCommandsTableRow(from.rows(inCommandsTableRows, it)) },
    )

    fun inCommandsTableRow(from: FlatInCommandsTableRow): TableRowOfCommands = TableRowOfCommands(
        label = from.label(),
        cells = list(from.cellsLength()) { inCommandsFact(from.cells(inCommandsTableRowCells, it)) },
    )

    fun inCommandsRunButton(from: FlatInCommandsRunButton): RunButtonOfCommands = RunButtonOfCommands(
        press = inCommandsHowPressed(from.press(inCommandsRunButtonPress)),
        isOn = from.isOn(),
    )

    fun inCommandsHowPressed(from: FlatInCommandsHowPressed): HowPressedOfCommands = HowPressedOfCommands(
        isHeld = from.isHeld(),
        isChecked = from.isChecked(),
    )

    fun inCommandsDoing(from: FlatInCommandsDoing): DoingOfCommands = when (val variant = from.variant()) {
        FlatInCommandsDoingVariant.ReadsFirst -> DoingOfCommands.ReadsFirst
        FlatInCommandsDoingVariant.Checks -> DoingOfCommands.Checks
        FlatInCommandsDoingVariant.Runs -> DoingOfCommands.Runs
        FlatInCommandsDoingVariant.WaitsForApproval -> DoingOfCommands.WaitsForApproval
        FlatInCommandsDoingVariant.LooksWhatHappened -> DoingOfCommands.LooksWhatHappened
        FlatInCommandsDoingVariant.Summarizes -> DoingOfCommands.Summarizes(
            summary = from.summary(inCommandsDoingSummarizesSummary)?.let { inCommandsSummary(it) },
        )
        else -> throw BadBytes("DoingOfCommands $variant")
    }

    fun inCommandsSummary(from: FlatInCommandsSummary): SummaryOfCommands = SummaryOfCommands(
        step = inCommandsSummaryStep(from.step(inCommandsSummaryStep)),
        total = if (from.hasTotal()) from.total() else null,
        done = if (from.hasDone()) from.done() else null,
        runs = if (from.hasRuns()) from.runs() else null,
        started = if (from.hasStarted()) from.started() else null,
        waiting = if (from.hasWaiting()) from.waiting() else null,
    )

    fun inCommandsSummaryStep(from: FlatInCommandsSummaryStep): SummaryStepOfCommands = when (val variant = from.variant()) {
        FlatInCommandsSummaryStepVariant.Runs -> SummaryStepOfCommands.Runs
        FlatInCommandsSummaryStepVariant.WaitsForAccount -> SummaryStepOfCommands.WaitsForAccount(until = if (from.hasUntil()) from.until() else null)
        FlatInCommandsSummaryStepVariant.WaitsForPerson -> SummaryStepOfCommands.WaitsForPerson
        FlatInCommandsSummaryStepVariant.WaitsForCapacity -> SummaryStepOfCommands.WaitsForCapacity
        FlatInCommandsSummaryStepVariant.Waits -> SummaryStepOfCommands.Waits
        FlatInCommandsSummaryStepVariant.FailedRun -> SummaryStepOfCommands.FailedRun(again = from.again())
        FlatInCommandsSummaryStepVariant.Paused -> SummaryStepOfCommands.Paused
        FlatInCommandsSummaryStepVariant.Finished -> SummaryStepOfCommands.Finished(ended = if (from.hasEnded()) from.ended() else null)
        FlatInCommandsSummaryStepVariant.Stopped -> SummaryStepOfCommands.Stopped(
            ended = if (from.hasEnded()) from.ended() else null,
            historyChanged = from.historyChanged(),
        )
        else -> throw BadBytes("SummaryStepOfCommands $variant")
    }

    fun inCommandsNotice(from: FlatInCommandsNotice): NoticeOfCommands = when (val variant = from.variant()) {
        FlatInCommandsNoticeVariant.NothingRan -> NoticeOfCommands.NothingRan(why = inCommandsWhyNothing(from.why(inCommandsNoticeNothingRanWhy)))
        FlatInCommandsNoticeVariant.Hold -> NoticeOfCommands.Hold
        FlatInCommandsNoticeVariant.NotChecked -> NoticeOfCommands.NotChecked
        FlatInCommandsNoticeVariant.CheckNotPossible -> NoticeOfCommands.CheckNotPossible
        FlatInCommandsNoticeVariant.ReplyNotEnded -> NoticeOfCommands.ReplyNotEnded
        FlatInCommandsNoticeVariant.HasChanged -> NoticeOfCommands.HasChanged
        else -> throw BadBytes("NoticeOfCommands $variant")
    }

    fun inCommandsWhyNothing(from: FlatInCommandsWhyNothing): WhyNothingOfCommands = when (val variant = from.variant()) {
        FlatInCommandsWhyNothingVariant.Stale -> WhyNothingOfCommands.Stale
        FlatInCommandsWhyNothingVariant.NotReady -> WhyNothingOfCommands.NotReady
        FlatInCommandsWhyNothingVariant.NotReached -> WhyNothingOfCommands.NotReached
        FlatInCommandsWhyNothingVariant.NotStored -> WhyNothingOfCommands.NotStored
        FlatInCommandsWhyNothingVariant.NotAllowed -> WhyNothingOfCommands.NotAllowed
        FlatInCommandsWhyNothingVariant.ValueNotTaken -> WhyNothingOfCommands.ValueNotTaken
        FlatInCommandsWhyNothingVariant.Said -> WhyNothingOfCommands.Said(word = from.word())
        FlatInCommandsWhyNothingVariant.Refused -> WhyNothingOfCommands.Refused(code = from.code())
        else -> throw BadBytes("WhyNothingOfCommands $variant")
    }

    fun inCommandsEnded(from: FlatInCommandsEnded): EndedOfCommands = EndedOfCommands(
        key = inCommandsCommandKey(from.key(inCommandsEndedKey)),
        title = from.title(),
        how = inCommandsHow(from.how(inCommandsEndedHow)),
        facts = list(from.factsLength()) { inCommandsFact(from.facts(inCommandsEndedFacts, it)) },
        opens = from.opens(inCommandsEndedOpens)?.let { inCommandsOpens(it) },
    )

    fun inCommandsHow(from: FlatInCommandsHow): HowOfCommands = when (val variant = from.variant()) {
        FlatInCommandsHowVariant.Applied -> HowOfCommands.Applied
        FlatInCommandsHowVariant.Scheduled -> HowOfCommands.Scheduled
        FlatInCommandsHowVariant.Started -> HowOfCommands.Started
        FlatInCommandsHowVariant.StopIncomplete -> HowOfCommands.StopIncomplete
        FlatInCommandsHowVariant.ReplyNotEnded -> HowOfCommands.ReplyNotEnded
        FlatInCommandsHowVariant.NothingRan -> HowOfCommands.NothingRan(why = inCommandsWhyNothing(from.why(inCommandsHowNothingRanWhy)))
        FlatInCommandsHowVariant.OtherWord -> HowOfCommands.OtherWord(word = from.word())
        FlatInCommandsHowVariant.Open -> HowOfCommands.Open
        else -> throw BadBytes("HowOfCommands $variant")
    }

    fun inCommandsOpens(from: FlatInCommandsOpens): OpensOfCommands = OpensOfCommands(
        kind = inCommandsOpensKind(from.kind()),
        id = from.id(),
    )

    fun inCommandsOpensKind(number: Int): OpensKindOfCommands = OpensKindOfCommands.entries[number]

    fun inCommandsOpenRun(from: FlatInCommandsOpenRun): OpenRunOfCommands = OpenRunOfCommands(
        key = inCommandsCommandKey(from.key(inCommandsOpenRunKey)),
        title = from.title(),
    )
}
