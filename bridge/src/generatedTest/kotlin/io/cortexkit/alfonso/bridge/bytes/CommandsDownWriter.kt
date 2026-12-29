// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.commands.Card as CardOfCommands
import io.cortexkit.alfonso.bridge.commands.ChoiceOption as ChoiceOptionOfCommands
import io.cortexkit.alfonso.bridge.commands.CommandKey as CommandKeyOfCommands
import io.cortexkit.alfonso.bridge.commands.Doing as DoingOfCommands
import io.cortexkit.alfonso.bridge.commands.Ended as EndedOfCommands
import io.cortexkit.alfonso.bridge.commands.Fact as FactOfCommands
import io.cortexkit.alfonso.bridge.commands.Field as FieldOfCommands
import io.cortexkit.alfonso.bridge.commands.Figure as FigureOfCommands
import io.cortexkit.alfonso.bridge.commands.How as HowOfCommands
import io.cortexkit.alfonso.bridge.commands.HowPressed as HowPressedOfCommands
import io.cortexkit.alfonso.bridge.commands.ListRow as ListRowOfCommands
import io.cortexkit.alfonso.bridge.commands.Notice as NoticeOfCommands
import io.cortexkit.alfonso.bridge.commands.OpenRun as OpenRunOfCommands
import io.cortexkit.alfonso.bridge.commands.Opens as OpensOfCommands
import io.cortexkit.alfonso.bridge.commands.Page as PageOfCommands
import io.cortexkit.alfonso.bridge.commands.Preview as PreviewOfCommands
import io.cortexkit.alfonso.bridge.commands.Row as RowOfCommands
import io.cortexkit.alfonso.bridge.commands.RunButton as RunButtonOfCommands
import io.cortexkit.alfonso.bridge.commands.Shown as ShownOfCommands
import io.cortexkit.alfonso.bridge.commands.Summary as SummaryOfCommands
import io.cortexkit.alfonso.bridge.commands.SummaryStep as SummaryStepOfCommands
import io.cortexkit.alfonso.bridge.commands.Table as TableOfCommands
import io.cortexkit.alfonso.bridge.commands.TableRow as TableRowOfCommands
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

/** Each function puts one value into the buffer and returns its place there. */
internal class CommandsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inCommandsPage(from: PageOfCommands): Int {
        val list = places(from.list) { inCommandsListRow(it) }
        val card = from.card?.let { inCommandsCard(it) } ?: 0
        val end = from.end?.let { inCommandsEnded(it) } ?: 0
        val openRun = from.openRun?.let { inCommandsOpenRun(it) } ?: 0
        val summary = from.summary?.let { inCommandsSummary(it) } ?: 0
        FlatInCommandsPage.startInCommandsPage(to)
        FlatInCommandsPage.addList(to, list)
        FlatInCommandsPage.addCard(to, card)
        FlatInCommandsPage.addEnd(to, end)
        FlatInCommandsPage.addOpenRun(to, openRun)
        FlatInCommandsPage.addSummary(to, summary)
        return FlatInCommandsPage.endInCommandsPage(to)
    }

    fun inCommandsListRow(from: ListRowOfCommands): Int {
        val key = inCommandsCommandKey(from.key)
        val title = text(from.title)
        val summary = text(from.summary)
        FlatInCommandsListRow.startInCommandsListRow(to)
        FlatInCommandsListRow.addKey(to, key)
        FlatInCommandsListRow.addTitle(to, title)
        FlatInCommandsListRow.addSummary(to, summary)
        return FlatInCommandsListRow.endInCommandsListRow(to)
    }

    fun inCommandsCommandKey(from: CommandKeyOfCommands): Int {
        val service = text(from.service)
        val id = text(from.id)
        FlatInCommandsCommandKey.startInCommandsCommandKey(to)
        FlatInCommandsCommandKey.addService(to, service)
        FlatInCommandsCommandKey.addId(to, id)
        return FlatInCommandsCommandKey.endInCommandsCommandKey(to)
    }

    fun inCommandsCard(from: CardOfCommands): Int {
        val key = inCommandsCommandKey(from.key)
        val title = text(from.title)
        val rows = places(from.rows) { inCommandsRow(it) }
        val preview = inCommandsPreview(from.preview)
        val run = from.run?.let { inCommandsRunButton(it) } ?: 0
        val doing = from.doing?.let { inCommandsDoing(it) } ?: 0
        val notice = from.notice?.let { inCommandsNotice(it) } ?: 0
        FlatInCommandsCard.startInCommandsCard(to)
        FlatInCommandsCard.addKey(to, key)
        FlatInCommandsCard.addTitle(to, title)
        FlatInCommandsCard.addRows(to, rows)
        FlatInCommandsCard.addCanBeChanged(to, from.canBeChanged)
        FlatInCommandsCard.addPreview(to, preview)
        FlatInCommandsCard.addRun(to, run)
        FlatInCommandsCard.addDoing(to, doing)
        FlatInCommandsCard.addNotice(to, notice)
        FlatInCommandsCard.addJoinsSummary(to, from.joinsSummary)
        FlatInCommandsCard.addCanBeDropped(to, from.canBeDropped)
        return FlatInCommandsCard.endInCommandsCard(to)
    }

    fun inCommandsRow(from: RowOfCommands): Int {
        val key = text(from.key)
        val label = text(from.label)
        val field = inCommandsField(from.field)
        FlatInCommandsRow.startInCommandsRow(to)
        FlatInCommandsRow.addKey(to, key)
        FlatInCommandsRow.addLabel(to, label)
        FlatInCommandsRow.addField(to, field)
        FlatInCommandsRow.addIsNotTaken(to, from.isNotTaken)
        return FlatInCommandsRow.endInCommandsRow(to)
    }

    fun inCommandsField(from: FieldOfCommands): Int = when (from) {
        is FieldOfCommands.Text -> {
            val text = text(from.text)
            FlatInCommandsField.startInCommandsField(to)
            FlatInCommandsField.addVariant(to, FlatInCommandsFieldVariant.Text)
            FlatInCommandsField.addText(to, text)
            FlatInCommandsField.endInCommandsField(to)
        }
        is FieldOfCommands.Number -> {
            val text = text(from.text)
            FlatInCommandsField.startInCommandsField(to)
            FlatInCommandsField.addVariant(to, FlatInCommandsFieldVariant.Number)
            FlatInCommandsField.addText(to, text)
            FlatInCommandsField.endInCommandsField(to)
        }
        is FieldOfCommands.Fonso -> {
            val name = text(from.name)
            FlatInCommandsField.startInCommandsField(to)
            FlatInCommandsField.addVariant(to, FlatInCommandsFieldVariant.Fonso)
            FlatInCommandsField.addName(to, name)
            FlatInCommandsField.endInCommandsField(to)
        }
        is FieldOfCommands.Choice -> {
            val options = places(from.options) { inCommandsChoiceOption(it) }
            val chosen = from.chosen?.let { text(it) } ?: 0
            FlatInCommandsField.startInCommandsField(to)
            FlatInCommandsField.addVariant(to, FlatInCommandsFieldVariant.Choice)
            FlatInCommandsField.addOptions(to, options)
            FlatInCommandsField.addChosen(to, chosen)
            FlatInCommandsField.endInCommandsField(to)
        }
        is FieldOfCommands.Switch -> {
            FlatInCommandsField.startInCommandsField(to)
            FlatInCommandsField.addVariant(to, FlatInCommandsFieldVariant.Switch)
            FlatInCommandsField.addIsOn(to, from.isOn)
            FlatInCommandsField.endInCommandsField(to)
        }
        FieldOfCommands.Fixed -> {
            FlatInCommandsField.startInCommandsField(to)
            FlatInCommandsField.addVariant(to, FlatInCommandsFieldVariant.Fixed)
            FlatInCommandsField.endInCommandsField(to)
        }
    }

    fun inCommandsChoiceOption(from: ChoiceOptionOfCommands): Int {
        val value = text(from.value)
        val label = text(from.label)
        FlatInCommandsChoiceOption.startInCommandsChoiceOption(to)
        FlatInCommandsChoiceOption.addValue(to, value)
        FlatInCommandsChoiceOption.addLabel(to, label)
        return FlatInCommandsChoiceOption.endInCommandsChoiceOption(to)
    }

    fun inCommandsPreview(from: PreviewOfCommands): Int {
        val shown = from.shown?.let { inCommandsShown(it) } ?: 0
        FlatInCommandsPreview.startInCommandsPreview(to)
        FlatInCommandsPreview.addState(to, from.state.ordinal)
        FlatInCommandsPreview.addShown(to, shown)
        return FlatInCommandsPreview.endInCommandsPreview(to)
    }

    fun inCommandsShown(from: ShownOfCommands): Int {
        val reason = from.reason?.let { text(it) } ?: 0
        val effect = from.effect?.let { text(it) } ?: 0
        val facts = places(from.facts) { inCommandsFact(it) }
        val figure = from.figure?.let { inCommandsFigure(it) } ?: 0
        val table = from.table?.let { inCommandsTable(it) } ?: 0
        FlatInCommandsShown.startInCommandsShown(to)
        FlatInCommandsShown.addId(to, from.id.number)
        FlatInCommandsShown.addAsked(to, from.asked)
        FlatInCommandsShown.addIsPossible(to, from.isPossible)
        FlatInCommandsShown.addReason(to, reason)
        FlatInCommandsShown.addEffect(to, effect)
        FlatInCommandsShown.addFacts(to, facts)
        FlatInCommandsShown.addFigure(to, figure)
        FlatInCommandsShown.addTable(to, table)
        return FlatInCommandsShown.endInCommandsShown(to)
    }

    fun inCommandsFact(from: FactOfCommands): Int {
        val label = text(from.label)
        val text = from.text?.let { text(it) } ?: 0
        FlatInCommandsFact.startInCommandsFact(to)
        FlatInCommandsFact.addLabel(to, label)
        FlatInCommandsFact.addText(to, text)
        FlatInCommandsFact.addTone(to, from.tone.ordinal)
        from.kind?.let { present { FlatInCommandsFact.addKind(to, it.ordinal) } }
        return FlatInCommandsFact.endInCommandsFact(to)
    }

    fun inCommandsFigure(from: FigureOfCommands): Int {
        val then = inCommandsFact(from.then)
        val was = from.was?.let { text(it) } ?: 0
        FlatInCommandsFigure.startInCommandsFigure(to)
        FlatInCommandsFigure.addThen(to, then)
        FlatInCommandsFigure.addWas(to, was)
        return FlatInCommandsFigure.endInCommandsFigure(to)
    }

    fun inCommandsTable(from: TableOfCommands): Int {
        val columns = places(from.columns) { text(it) }
        val rows = places(from.rows) { inCommandsTableRow(it) }
        FlatInCommandsTable.startInCommandsTable(to)
        FlatInCommandsTable.addColumns(to, columns)
        FlatInCommandsTable.addRows(to, rows)
        return FlatInCommandsTable.endInCommandsTable(to)
    }

    fun inCommandsTableRow(from: TableRowOfCommands): Int {
        val label = text(from.label)
        val cells = places(from.cells) { inCommandsFact(it) }
        FlatInCommandsTableRow.startInCommandsTableRow(to)
        FlatInCommandsTableRow.addLabel(to, label)
        FlatInCommandsTableRow.addCells(to, cells)
        return FlatInCommandsTableRow.endInCommandsTableRow(to)
    }

    fun inCommandsRunButton(from: RunButtonOfCommands): Int {
        val press = inCommandsHowPressed(from.press)
        FlatInCommandsRunButton.startInCommandsRunButton(to)
        FlatInCommandsRunButton.addPress(to, press)
        FlatInCommandsRunButton.addIsOn(to, from.isOn)
        return FlatInCommandsRunButton.endInCommandsRunButton(to)
    }

    fun inCommandsHowPressed(from: HowPressedOfCommands): Int {
        FlatInCommandsHowPressed.startInCommandsHowPressed(to)
        FlatInCommandsHowPressed.addIsHeld(to, from.isHeld)
        FlatInCommandsHowPressed.addIsChecked(to, from.isChecked)
        return FlatInCommandsHowPressed.endInCommandsHowPressed(to)
    }

    fun inCommandsDoing(from: DoingOfCommands): Int = when (from) {
        DoingOfCommands.ReadsFirst -> {
            FlatInCommandsDoing.startInCommandsDoing(to)
            FlatInCommandsDoing.addVariant(to, FlatInCommandsDoingVariant.ReadsFirst)
            FlatInCommandsDoing.endInCommandsDoing(to)
        }
        DoingOfCommands.Checks -> {
            FlatInCommandsDoing.startInCommandsDoing(to)
            FlatInCommandsDoing.addVariant(to, FlatInCommandsDoingVariant.Checks)
            FlatInCommandsDoing.endInCommandsDoing(to)
        }
        DoingOfCommands.Runs -> {
            FlatInCommandsDoing.startInCommandsDoing(to)
            FlatInCommandsDoing.addVariant(to, FlatInCommandsDoingVariant.Runs)
            FlatInCommandsDoing.endInCommandsDoing(to)
        }
        DoingOfCommands.WaitsForApproval -> {
            FlatInCommandsDoing.startInCommandsDoing(to)
            FlatInCommandsDoing.addVariant(to, FlatInCommandsDoingVariant.WaitsForApproval)
            FlatInCommandsDoing.endInCommandsDoing(to)
        }
        DoingOfCommands.LooksWhatHappened -> {
            FlatInCommandsDoing.startInCommandsDoing(to)
            FlatInCommandsDoing.addVariant(to, FlatInCommandsDoingVariant.LooksWhatHappened)
            FlatInCommandsDoing.endInCommandsDoing(to)
        }
        is DoingOfCommands.Summarizes -> {
            val summary = from.summary?.let { inCommandsSummary(it) } ?: 0
            FlatInCommandsDoing.startInCommandsDoing(to)
            FlatInCommandsDoing.addVariant(to, FlatInCommandsDoingVariant.Summarizes)
            FlatInCommandsDoing.addSummary(to, summary)
            FlatInCommandsDoing.endInCommandsDoing(to)
        }
    }

    fun inCommandsSummary(from: SummaryOfCommands): Int {
        val step = inCommandsSummaryStep(from.step)
        FlatInCommandsSummary.startInCommandsSummary(to)
        FlatInCommandsSummary.addStep(to, step)
        from.total?.let { present { FlatInCommandsSummary.addTotal(to, it) } }
        from.done?.let { present { FlatInCommandsSummary.addDone(to, it) } }
        from.runs?.let { present { FlatInCommandsSummary.addRuns(to, it) } }
        from.started?.let { present { FlatInCommandsSummary.addStarted(to, it) } }
        from.waiting?.let { present { FlatInCommandsSummary.addWaiting(to, it) } }
        return FlatInCommandsSummary.endInCommandsSummary(to)
    }

    fun inCommandsSummaryStep(from: SummaryStepOfCommands): Int = when (from) {
        SummaryStepOfCommands.Runs -> {
            FlatInCommandsSummaryStep.startInCommandsSummaryStep(to)
            FlatInCommandsSummaryStep.addVariant(to, FlatInCommandsSummaryStepVariant.Runs)
            FlatInCommandsSummaryStep.endInCommandsSummaryStep(to)
        }
        is SummaryStepOfCommands.WaitsForAccount -> {
            FlatInCommandsSummaryStep.startInCommandsSummaryStep(to)
            FlatInCommandsSummaryStep.addVariant(to, FlatInCommandsSummaryStepVariant.WaitsForAccount)
            from.until?.let { present { FlatInCommandsSummaryStep.addUntil(to, it) } }
            FlatInCommandsSummaryStep.endInCommandsSummaryStep(to)
        }
        SummaryStepOfCommands.WaitsForPerson -> {
            FlatInCommandsSummaryStep.startInCommandsSummaryStep(to)
            FlatInCommandsSummaryStep.addVariant(to, FlatInCommandsSummaryStepVariant.WaitsForPerson)
            FlatInCommandsSummaryStep.endInCommandsSummaryStep(to)
        }
        SummaryStepOfCommands.WaitsForCapacity -> {
            FlatInCommandsSummaryStep.startInCommandsSummaryStep(to)
            FlatInCommandsSummaryStep.addVariant(to, FlatInCommandsSummaryStepVariant.WaitsForCapacity)
            FlatInCommandsSummaryStep.endInCommandsSummaryStep(to)
        }
        SummaryStepOfCommands.Waits -> {
            FlatInCommandsSummaryStep.startInCommandsSummaryStep(to)
            FlatInCommandsSummaryStep.addVariant(to, FlatInCommandsSummaryStepVariant.Waits)
            FlatInCommandsSummaryStep.endInCommandsSummaryStep(to)
        }
        is SummaryStepOfCommands.FailedRun -> {
            FlatInCommandsSummaryStep.startInCommandsSummaryStep(to)
            FlatInCommandsSummaryStep.addVariant(to, FlatInCommandsSummaryStepVariant.FailedRun)
            FlatInCommandsSummaryStep.addAgain(to, from.again)
            FlatInCommandsSummaryStep.endInCommandsSummaryStep(to)
        }
        SummaryStepOfCommands.Paused -> {
            FlatInCommandsSummaryStep.startInCommandsSummaryStep(to)
            FlatInCommandsSummaryStep.addVariant(to, FlatInCommandsSummaryStepVariant.Paused)
            FlatInCommandsSummaryStep.endInCommandsSummaryStep(to)
        }
        is SummaryStepOfCommands.Finished -> {
            FlatInCommandsSummaryStep.startInCommandsSummaryStep(to)
            FlatInCommandsSummaryStep.addVariant(to, FlatInCommandsSummaryStepVariant.Finished)
            from.ended?.let { present { FlatInCommandsSummaryStep.addEnded(to, it) } }
            FlatInCommandsSummaryStep.endInCommandsSummaryStep(to)
        }
        is SummaryStepOfCommands.Stopped -> {
            FlatInCommandsSummaryStep.startInCommandsSummaryStep(to)
            FlatInCommandsSummaryStep.addVariant(to, FlatInCommandsSummaryStepVariant.Stopped)
            from.ended?.let { present { FlatInCommandsSummaryStep.addEnded(to, it) } }
            FlatInCommandsSummaryStep.addHistoryChanged(to, from.historyChanged)
            FlatInCommandsSummaryStep.endInCommandsSummaryStep(to)
        }
    }

    fun inCommandsNotice(from: NoticeOfCommands): Int = when (from) {
        is NoticeOfCommands.NothingRan -> {
            val why = inCommandsWhyNothing(from.why)
            FlatInCommandsNotice.startInCommandsNotice(to)
            FlatInCommandsNotice.addVariant(to, FlatInCommandsNoticeVariant.NothingRan)
            FlatInCommandsNotice.addWhy(to, why)
            FlatInCommandsNotice.endInCommandsNotice(to)
        }
        NoticeOfCommands.Hold -> {
            FlatInCommandsNotice.startInCommandsNotice(to)
            FlatInCommandsNotice.addVariant(to, FlatInCommandsNoticeVariant.Hold)
            FlatInCommandsNotice.endInCommandsNotice(to)
        }
        NoticeOfCommands.NotChecked -> {
            FlatInCommandsNotice.startInCommandsNotice(to)
            FlatInCommandsNotice.addVariant(to, FlatInCommandsNoticeVariant.NotChecked)
            FlatInCommandsNotice.endInCommandsNotice(to)
        }
        NoticeOfCommands.CheckNotPossible -> {
            FlatInCommandsNotice.startInCommandsNotice(to)
            FlatInCommandsNotice.addVariant(to, FlatInCommandsNoticeVariant.CheckNotPossible)
            FlatInCommandsNotice.endInCommandsNotice(to)
        }
        NoticeOfCommands.ReplyNotEnded -> {
            FlatInCommandsNotice.startInCommandsNotice(to)
            FlatInCommandsNotice.addVariant(to, FlatInCommandsNoticeVariant.ReplyNotEnded)
            FlatInCommandsNotice.endInCommandsNotice(to)
        }
        NoticeOfCommands.HasChanged -> {
            FlatInCommandsNotice.startInCommandsNotice(to)
            FlatInCommandsNotice.addVariant(to, FlatInCommandsNoticeVariant.HasChanged)
            FlatInCommandsNotice.endInCommandsNotice(to)
        }
    }

    fun inCommandsWhyNothing(from: WhyNothingOfCommands): Int = when (from) {
        WhyNothingOfCommands.Stale -> {
            FlatInCommandsWhyNothing.startInCommandsWhyNothing(to)
            FlatInCommandsWhyNothing.addVariant(to, FlatInCommandsWhyNothingVariant.Stale)
            FlatInCommandsWhyNothing.endInCommandsWhyNothing(to)
        }
        WhyNothingOfCommands.NotReady -> {
            FlatInCommandsWhyNothing.startInCommandsWhyNothing(to)
            FlatInCommandsWhyNothing.addVariant(to, FlatInCommandsWhyNothingVariant.NotReady)
            FlatInCommandsWhyNothing.endInCommandsWhyNothing(to)
        }
        WhyNothingOfCommands.NotReached -> {
            FlatInCommandsWhyNothing.startInCommandsWhyNothing(to)
            FlatInCommandsWhyNothing.addVariant(to, FlatInCommandsWhyNothingVariant.NotReached)
            FlatInCommandsWhyNothing.endInCommandsWhyNothing(to)
        }
        WhyNothingOfCommands.NotStored -> {
            FlatInCommandsWhyNothing.startInCommandsWhyNothing(to)
            FlatInCommandsWhyNothing.addVariant(to, FlatInCommandsWhyNothingVariant.NotStored)
            FlatInCommandsWhyNothing.endInCommandsWhyNothing(to)
        }
        WhyNothingOfCommands.NotAllowed -> {
            FlatInCommandsWhyNothing.startInCommandsWhyNothing(to)
            FlatInCommandsWhyNothing.addVariant(to, FlatInCommandsWhyNothingVariant.NotAllowed)
            FlatInCommandsWhyNothing.endInCommandsWhyNothing(to)
        }
        WhyNothingOfCommands.ValueNotTaken -> {
            FlatInCommandsWhyNothing.startInCommandsWhyNothing(to)
            FlatInCommandsWhyNothing.addVariant(to, FlatInCommandsWhyNothingVariant.ValueNotTaken)
            FlatInCommandsWhyNothing.endInCommandsWhyNothing(to)
        }
        is WhyNothingOfCommands.Said -> {
            val word = text(from.word)
            FlatInCommandsWhyNothing.startInCommandsWhyNothing(to)
            FlatInCommandsWhyNothing.addVariant(to, FlatInCommandsWhyNothingVariant.Said)
            FlatInCommandsWhyNothing.addWord(to, word)
            FlatInCommandsWhyNothing.endInCommandsWhyNothing(to)
        }
        is WhyNothingOfCommands.Refused -> {
            val code = text(from.code)
            FlatInCommandsWhyNothing.startInCommandsWhyNothing(to)
            FlatInCommandsWhyNothing.addVariant(to, FlatInCommandsWhyNothingVariant.Refused)
            FlatInCommandsWhyNothing.addCode(to, code)
            FlatInCommandsWhyNothing.endInCommandsWhyNothing(to)
        }
    }

    fun inCommandsEnded(from: EndedOfCommands): Int {
        val key = inCommandsCommandKey(from.key)
        val title = text(from.title)
        val how = inCommandsHow(from.how)
        val facts = places(from.facts) { inCommandsFact(it) }
        val opens = from.opens?.let { inCommandsOpens(it) } ?: 0
        FlatInCommandsEnded.startInCommandsEnded(to)
        FlatInCommandsEnded.addKey(to, key)
        FlatInCommandsEnded.addTitle(to, title)
        FlatInCommandsEnded.addHow(to, how)
        FlatInCommandsEnded.addFacts(to, facts)
        FlatInCommandsEnded.addOpens(to, opens)
        return FlatInCommandsEnded.endInCommandsEnded(to)
    }

    fun inCommandsHow(from: HowOfCommands): Int = when (from) {
        HowOfCommands.Applied -> {
            FlatInCommandsHow.startInCommandsHow(to)
            FlatInCommandsHow.addVariant(to, FlatInCommandsHowVariant.Applied)
            FlatInCommandsHow.endInCommandsHow(to)
        }
        HowOfCommands.Scheduled -> {
            FlatInCommandsHow.startInCommandsHow(to)
            FlatInCommandsHow.addVariant(to, FlatInCommandsHowVariant.Scheduled)
            FlatInCommandsHow.endInCommandsHow(to)
        }
        HowOfCommands.Started -> {
            FlatInCommandsHow.startInCommandsHow(to)
            FlatInCommandsHow.addVariant(to, FlatInCommandsHowVariant.Started)
            FlatInCommandsHow.endInCommandsHow(to)
        }
        HowOfCommands.StopIncomplete -> {
            FlatInCommandsHow.startInCommandsHow(to)
            FlatInCommandsHow.addVariant(to, FlatInCommandsHowVariant.StopIncomplete)
            FlatInCommandsHow.endInCommandsHow(to)
        }
        HowOfCommands.ReplyNotEnded -> {
            FlatInCommandsHow.startInCommandsHow(to)
            FlatInCommandsHow.addVariant(to, FlatInCommandsHowVariant.ReplyNotEnded)
            FlatInCommandsHow.endInCommandsHow(to)
        }
        is HowOfCommands.NothingRan -> {
            val why = inCommandsWhyNothing(from.why)
            FlatInCommandsHow.startInCommandsHow(to)
            FlatInCommandsHow.addVariant(to, FlatInCommandsHowVariant.NothingRan)
            FlatInCommandsHow.addWhy(to, why)
            FlatInCommandsHow.endInCommandsHow(to)
        }
        is HowOfCommands.OtherWord -> {
            val word = text(from.word)
            FlatInCommandsHow.startInCommandsHow(to)
            FlatInCommandsHow.addVariant(to, FlatInCommandsHowVariant.OtherWord)
            FlatInCommandsHow.addWord(to, word)
            FlatInCommandsHow.endInCommandsHow(to)
        }
        HowOfCommands.Open -> {
            FlatInCommandsHow.startInCommandsHow(to)
            FlatInCommandsHow.addVariant(to, FlatInCommandsHowVariant.Open)
            FlatInCommandsHow.endInCommandsHow(to)
        }
    }

    fun inCommandsOpens(from: OpensOfCommands): Int {
        val id = text(from.id)
        FlatInCommandsOpens.startInCommandsOpens(to)
        FlatInCommandsOpens.addKind(to, from.kind.ordinal)
        FlatInCommandsOpens.addId(to, id)
        return FlatInCommandsOpens.endInCommandsOpens(to)
    }

    fun inCommandsOpenRun(from: OpenRunOfCommands): Int {
        val key = inCommandsCommandKey(from.key)
        val title = text(from.title)
        FlatInCommandsOpenRun.startInCommandsOpenRun(to)
        FlatInCommandsOpenRun.addKey(to, key)
        FlatInCommandsOpenRun.addTitle(to, title)
        return FlatInCommandsOpenRun.endInCommandsOpenRun(to)
    }
}
