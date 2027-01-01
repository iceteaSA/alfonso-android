// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.details.Card as CardOfDetails
import io.cortexkit.alfonso.bridge.details.ClosedAsk as ClosedAskOfDetails
import io.cortexkit.alfonso.bridge.details.Doing as DoingOfDetails
import io.cortexkit.alfonso.bridge.details.Event as EventOfDetails
import io.cortexkit.alfonso.bridge.details.Happened as HappenedOfDetails
import io.cortexkit.alfonso.bridge.details.How as HowOfDetails
import io.cortexkit.alfonso.bridge.details.ItemChange as ItemChangeOfDetails
import io.cortexkit.alfonso.bridge.details.KindChoice as KindChoiceOfDetails
import io.cortexkit.alfonso.bridge.details.ModelName as ModelNameOfDetails
import io.cortexkit.alfonso.bridge.details.Outcome as OutcomeOfDetails
import io.cortexkit.alfonso.bridge.details.Score as ScoreOfDetails
import io.cortexkit.alfonso.bridge.details.Session as SessionOfDetails
import io.cortexkit.alfonso.bridge.details.Transcript as TranscriptOfDetails
import io.cortexkit.alfonso.bridge.details.WaitRetry as WaitRetryOfDetails
import io.cortexkit.alfonso.bridge.details.WaitingForLaunch as WaitingForLaunchOfDetails
import io.cortexkit.alfonso.bridge.details.WholeRequest as WholeRequestOfDetails
import io.cortexkit.alfonso.bridge.details.WorkKey as WorkKeyOfDetails
import io.cortexkit.alfonso.bridge.details.WorkKind as WorkKindOfDetails
import io.cortexkit.alfonso.bridge.details.WorkRow as WorkRowOfDetails
import io.cortexkit.alfonso.bridge.details.WorkTime as WorkTimeOfDetails
import io.cortexkit.alfonso.bridge.flat.InDetailsCard as FlatInDetailsCard
import io.cortexkit.alfonso.bridge.flat.InDetailsClosedAsk as FlatInDetailsClosedAsk
import io.cortexkit.alfonso.bridge.flat.InDetailsDoing as FlatInDetailsDoing
import io.cortexkit.alfonso.bridge.flat.InDetailsDoingVariant as FlatInDetailsDoingVariant
import io.cortexkit.alfonso.bridge.flat.InDetailsEvent as FlatInDetailsEvent
import io.cortexkit.alfonso.bridge.flat.InDetailsHappened as FlatInDetailsHappened
import io.cortexkit.alfonso.bridge.flat.InDetailsHappenedVariant as FlatInDetailsHappenedVariant
import io.cortexkit.alfonso.bridge.flat.InDetailsHow as FlatInDetailsHow
import io.cortexkit.alfonso.bridge.flat.InDetailsHowVariant as FlatInDetailsHowVariant
import io.cortexkit.alfonso.bridge.flat.InDetailsItemChange as FlatInDetailsItemChange
import io.cortexkit.alfonso.bridge.flat.InDetailsItemChangeVariant as FlatInDetailsItemChangeVariant
import io.cortexkit.alfonso.bridge.flat.InDetailsKindChoice as FlatInDetailsKindChoice
import io.cortexkit.alfonso.bridge.flat.InDetailsModelName as FlatInDetailsModelName
import io.cortexkit.alfonso.bridge.flat.InDetailsOutcome as FlatInDetailsOutcome
import io.cortexkit.alfonso.bridge.flat.InDetailsOutcomeVariant as FlatInDetailsOutcomeVariant
import io.cortexkit.alfonso.bridge.flat.InDetailsScore as FlatInDetailsScore
import io.cortexkit.alfonso.bridge.flat.InDetailsSession as FlatInDetailsSession
import io.cortexkit.alfonso.bridge.flat.InDetailsTranscript as FlatInDetailsTranscript
import io.cortexkit.alfonso.bridge.flat.InDetailsWaitRetry as FlatInDetailsWaitRetry
import io.cortexkit.alfonso.bridge.flat.InDetailsWaitingForLaunch as FlatInDetailsWaitingForLaunch
import io.cortexkit.alfonso.bridge.flat.InDetailsWholeRequest as FlatInDetailsWholeRequest
import io.cortexkit.alfonso.bridge.flat.InDetailsWholeRequestVariant as FlatInDetailsWholeRequestVariant
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKey as FlatInDetailsWorkKey
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKind as FlatInDetailsWorkKind
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKindVariant as FlatInDetailsWorkKindVariant
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkRow as FlatInDetailsWorkRow
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkTime as FlatInDetailsWorkTime
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkTimeVariant as FlatInDetailsWorkTimeVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class DetailsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inDetailsWorkRow(from: WorkRowOfDetails): Int {
        val key = inDetailsWorkKey(from.key)
        val title = from.title?.let { text(it.text) } ?: 0
        val doing = inDetailsDoing(from.doing)
        val failure = from.failure?.let { text(it.text) } ?: 0
        val trouble = from.trouble?.let { all.causes.inCausesTrouble(it) } ?: 0
        val time = inDetailsWorkTime(from.time)
        val model = from.model?.let { inDetailsModelName(it) } ?: 0
        val score = from.score?.let { inDetailsScore(it) } ?: 0
        val of = from.of?.let { text(it.text) } ?: 0
        val transcript = from.transcript?.let { inDetailsTranscript(it) } ?: 0
        val launchWait = from.launchWait?.let { inDetailsWaitingForLaunch(it) } ?: 0
        FlatInDetailsWorkRow.startInDetailsWorkRow(to)
        FlatInDetailsWorkRow.addKey(to, key)
        FlatInDetailsWorkRow.addTitle(to, title)
        FlatInDetailsWorkRow.addDoing(to, doing)
        FlatInDetailsWorkRow.addFailure(to, failure)
        FlatInDetailsWorkRow.addTrouble(to, trouble)
        FlatInDetailsWorkRow.addTime(to, time)
        FlatInDetailsWorkRow.addModel(to, model)
        FlatInDetailsWorkRow.addScore(to, score)
        FlatInDetailsWorkRow.addBelow(to, from.below)
        FlatInDetailsWorkRow.addOf(to, of)
        FlatInDetailsWorkRow.addTranscript(to, transcript)
        FlatInDetailsWorkRow.addCanOpen(to, from.canOpen)
        from.day?.let { present { FlatInDetailsWorkRow.addDay(to, it) } }
        FlatInDetailsWorkRow.addLaunchWait(to, launchWait)
        return FlatInDetailsWorkRow.endInDetailsWorkRow(to)
    }

    fun inDetailsWorkKey(from: WorkKeyOfDetails): Int {
        val kind = inDetailsWorkKind(from.kind)
        val id = text(from.id)
        FlatInDetailsWorkKey.startInDetailsWorkKey(to)
        FlatInDetailsWorkKey.addKind(to, kind)
        FlatInDetailsWorkKey.addId(to, id)
        return FlatInDetailsWorkKey.endInDetailsWorkKey(to)
    }

    fun inDetailsWorkKind(from: WorkKindOfDetails): Int = when (from) {
        WorkKindOfDetails.Mason -> {
            FlatInDetailsWorkKind.startInDetailsWorkKind(to)
            FlatInDetailsWorkKind.addVariant(to, FlatInDetailsWorkKindVariant.Mason)
            FlatInDetailsWorkKind.endInDetailsWorkKind(to)
        }
        WorkKindOfDetails.Sidekick -> {
            FlatInDetailsWorkKind.startInDetailsWorkKind(to)
            FlatInDetailsWorkKind.addVariant(to, FlatInDetailsWorkKindVariant.Sidekick)
            FlatInDetailsWorkKind.endInDetailsWorkKind(to)
        }
        WorkKindOfDetails.Consult -> {
            FlatInDetailsWorkKind.startInDetailsWorkKind(to)
            FlatInDetailsWorkKind.addVariant(to, FlatInDetailsWorkKindVariant.Consult)
            FlatInDetailsWorkKind.endInDetailsWorkKind(to)
        }
        WorkKindOfDetails.Campaign -> {
            FlatInDetailsWorkKind.startInDetailsWorkKind(to)
            FlatInDetailsWorkKind.addVariant(to, FlatInDetailsWorkKindVariant.Campaign)
            FlatInDetailsWorkKind.endInDetailsWorkKind(to)
        }
        is WorkKindOfDetails.Other -> {
            val word = text(from.word)
            FlatInDetailsWorkKind.startInDetailsWorkKind(to)
            FlatInDetailsWorkKind.addVariant(to, FlatInDetailsWorkKindVariant.Other)
            FlatInDetailsWorkKind.addWord(to, word)
            FlatInDetailsWorkKind.endInDetailsWorkKind(to)
        }
    }

    fun inDetailsDoing(from: DoingOfDetails): Int = when (from) {
        DoingOfDetails.Running -> {
            FlatInDetailsDoing.startInDetailsDoing(to)
            FlatInDetailsDoing.addVariant(to, FlatInDetailsDoingVariant.Running)
            FlatInDetailsDoing.endInDetailsDoing(to)
        }
        DoingOfDetails.WaitsForAnswer -> {
            FlatInDetailsDoing.startInDetailsDoing(to)
            FlatInDetailsDoing.addVariant(to, FlatInDetailsDoingVariant.WaitsForAnswer)
            FlatInDetailsDoing.endInDetailsDoing(to)
        }
        DoingOfDetails.WaitsForResearch -> {
            FlatInDetailsDoing.startInDetailsDoing(to)
            FlatInDetailsDoing.addVariant(to, FlatInDetailsDoingVariant.WaitsForResearch)
            FlatInDetailsDoing.endInDetailsDoing(to)
        }
        is DoingOfDetails.WaitsForMoney -> {
            FlatInDetailsDoing.startInDetailsDoing(to)
            FlatInDetailsDoing.addVariant(to, FlatInDetailsDoingVariant.WaitsForMoney)
            from.resetsAt?.let { present { FlatInDetailsDoing.addResetsAt(to, it) } }
            FlatInDetailsDoing.endInDetailsDoing(to)
        }
        DoingOfDetails.Waiting -> {
            FlatInDetailsDoing.startInDetailsDoing(to)
            FlatInDetailsDoing.addVariant(to, FlatInDetailsDoingVariant.Waiting)
            FlatInDetailsDoing.endInDetailsDoing(to)
        }
        is DoingOfDetails.Paused -> {
            val reason = from.reason?.let { text(it.text) } ?: 0
            FlatInDetailsDoing.startInDetailsDoing(to)
            FlatInDetailsDoing.addVariant(to, FlatInDetailsDoingVariant.Paused)
            FlatInDetailsDoing.addReason(to, reason)
            FlatInDetailsDoing.endInDetailsDoing(to)
        }
        is DoingOfDetails.Ended -> {
            val how = inDetailsHow(from.how)
            FlatInDetailsDoing.startInDetailsDoing(to)
            FlatInDetailsDoing.addVariant(to, FlatInDetailsDoingVariant.Ended)
            FlatInDetailsDoing.addHow(to, how)
            FlatInDetailsDoing.endInDetailsDoing(to)
        }
        is DoingOfDetails.Other -> {
            val word = text(from.word)
            FlatInDetailsDoing.startInDetailsDoing(to)
            FlatInDetailsDoing.addVariant(to, FlatInDetailsDoingVariant.Other)
            FlatInDetailsDoing.addWord(to, word)
            FlatInDetailsDoing.endInDetailsDoing(to)
        }
        DoingOfDetails.Unknown -> {
            FlatInDetailsDoing.startInDetailsDoing(to)
            FlatInDetailsDoing.addVariant(to, FlatInDetailsDoingVariant.Unknown)
            FlatInDetailsDoing.endInDetailsDoing(to)
        }
    }

    fun inDetailsHow(from: HowOfDetails): Int = when (from) {
        HowOfDetails.Done -> {
            FlatInDetailsHow.startInDetailsHow(to)
            FlatInDetailsHow.addVariant(to, FlatInDetailsHowVariant.Done)
            FlatInDetailsHow.endInDetailsHow(to)
        }
        HowOfDetails.Failed -> {
            FlatInDetailsHow.startInDetailsHow(to)
            FlatInDetailsHow.addVariant(to, FlatInDetailsHowVariant.Failed)
            FlatInDetailsHow.endInDetailsHow(to)
        }
        HowOfDetails.Stopped -> {
            FlatInDetailsHow.startInDetailsHow(to)
            FlatInDetailsHow.addVariant(to, FlatInDetailsHowVariant.Stopped)
            FlatInDetailsHow.endInDetailsHow(to)
        }
        is HowOfDetails.Other -> {
            val word = text(from.word)
            FlatInDetailsHow.startInDetailsHow(to)
            FlatInDetailsHow.addVariant(to, FlatInDetailsHowVariant.Other)
            FlatInDetailsHow.addWord(to, word)
            FlatInDetailsHow.endInDetailsHow(to)
        }
    }

    fun inDetailsWorkTime(from: WorkTimeOfDetails): Int = when (from) {
        is WorkTimeOfDetails.Since -> {
            FlatInDetailsWorkTime.startInDetailsWorkTime(to)
            FlatInDetailsWorkTime.addVariant(to, FlatInDetailsWorkTimeVariant.Since)
            FlatInDetailsWorkTime.addSince(to, from.since)
            FlatInDetailsWorkTime.addPausedFor(to, from.pausedFor)
            FlatInDetailsWorkTime.endInDetailsWorkTime(to)
        }
        is WorkTimeOfDetails.InState -> {
            FlatInDetailsWorkTime.startInDetailsWorkTime(to)
            FlatInDetailsWorkTime.addVariant(to, FlatInDetailsWorkTimeVariant.InState)
            FlatInDetailsWorkTime.addSince(to, from.since)
            FlatInDetailsWorkTime.endInDetailsWorkTime(to)
        }
        is WorkTimeOfDetails.Took -> {
            FlatInDetailsWorkTime.startInDetailsWorkTime(to)
            FlatInDetailsWorkTime.addVariant(to, FlatInDetailsWorkTimeVariant.Took)
            FlatInDetailsWorkTime.addTime(to, from.time)
            FlatInDetailsWorkTime.addBegan(to, from.began)
            FlatInDetailsWorkTime.addEnded(to, from.ended)
            FlatInDetailsWorkTime.endInDetailsWorkTime(to)
        }
        WorkTimeOfDetails.Unknown -> {
            FlatInDetailsWorkTime.startInDetailsWorkTime(to)
            FlatInDetailsWorkTime.addVariant(to, FlatInDetailsWorkTimeVariant.Unknown)
            FlatInDetailsWorkTime.endInDetailsWorkTime(to)
        }
    }

    fun inDetailsModelName(from: ModelNameOfDetails): Int {
        val provider = from.provider?.let { text(it) } ?: 0
        val name = text(from.name)
        FlatInDetailsModelName.startInDetailsModelName(to)
        FlatInDetailsModelName.addProvider(to, provider)
        FlatInDetailsModelName.addName(to, name)
        return FlatInDetailsModelName.endInDetailsModelName(to)
    }

    fun inDetailsScore(from: ScoreOfDetails): Int {
        FlatInDetailsScore.startInDetailsScore(to)
        FlatInDetailsScore.addTenths(to, from.tenths)
        return FlatInDetailsScore.endInDetailsScore(to)
    }

    fun inDetailsTranscript(from: TranscriptOfDetails): Int {
        val runner = text(from.runner)
        val harness = text(from.harness)
        val session = text(from.session)
        FlatInDetailsTranscript.startInDetailsTranscript(to)
        FlatInDetailsTranscript.addRunner(to, runner)
        FlatInDetailsTranscript.addHarness(to, harness)
        FlatInDetailsTranscript.addSession(to, session)
        return FlatInDetailsTranscript.endInDetailsTranscript(to)
    }

    fun inDetailsWaitingForLaunch(from: WaitingForLaunchOfDetails): Int {
        val reasons = places(from.reasons) { all.sentences.inSentencesSentence(it) }
        val nextTry = from.nextTry?.let { inDetailsWaitRetry(it) } ?: 0
        FlatInDetailsWaitingForLaunch.startInDetailsWaitingForLaunch(to)
        FlatInDetailsWaitingForLaunch.addReasons(to, reasons)
        FlatInDetailsWaitingForLaunch.addNextTry(to, nextTry)
        return FlatInDetailsWaitingForLaunch.endInDetailsWaitingForLaunch(to)
    }

    fun inDetailsWaitRetry(from: WaitRetryOfDetails): Int {
        val words = all.sentences.inSentencesSentence(from.words)
        FlatInDetailsWaitRetry.startInDetailsWaitRetry(to)
        FlatInDetailsWaitRetry.addAt(to, from.at)
        FlatInDetailsWaitRetry.addWords(to, words)
        return FlatInDetailsWaitRetry.endInDetailsWaitRetry(to)
    }

    fun inDetailsClosedAsk(from: ClosedAskOfDetails): Int {
        val id = text(from.id.text)
        val question = text(from.question.text)
        val outcome = inDetailsOutcome(from.outcome)
        val answer = from.answer?.let { text(it) } ?: 0
        FlatInDetailsClosedAsk.startInDetailsClosedAsk(to)
        FlatInDetailsClosedAsk.addId(to, id)
        FlatInDetailsClosedAsk.addQuestion(to, question)
        FlatInDetailsClosedAsk.addOutcome(to, outcome)
        FlatInDetailsClosedAsk.addAnswer(to, answer)
        from.closedAt?.let { present { FlatInDetailsClosedAsk.addClosedAt(to, it) } }
        return FlatInDetailsClosedAsk.endInDetailsClosedAsk(to)
    }

    fun inDetailsOutcome(from: OutcomeOfDetails): Int = when (from) {
        OutcomeOfDetails.Answered -> {
            FlatInDetailsOutcome.startInDetailsOutcome(to)
            FlatInDetailsOutcome.addVariant(to, FlatInDetailsOutcomeVariant.Answered)
            FlatInDetailsOutcome.endInDetailsOutcome(to)
        }
        OutcomeOfDetails.Dismissed -> {
            FlatInDetailsOutcome.startInDetailsOutcome(to)
            FlatInDetailsOutcome.addVariant(to, FlatInDetailsOutcomeVariant.Dismissed)
            FlatInDetailsOutcome.endInDetailsOutcome(to)
        }
        OutcomeOfDetails.Expired -> {
            FlatInDetailsOutcome.startInDetailsOutcome(to)
            FlatInDetailsOutcome.addVariant(to, FlatInDetailsOutcomeVariant.Expired)
            FlatInDetailsOutcome.endInDetailsOutcome(to)
        }
        is OutcomeOfDetails.Other -> {
            val word = text(from.word)
            FlatInDetailsOutcome.startInDetailsOutcome(to)
            FlatInDetailsOutcome.addVariant(to, FlatInDetailsOutcomeVariant.Other)
            FlatInDetailsOutcome.addWord(to, word)
            FlatInDetailsOutcome.endInDetailsOutcome(to)
        }
    }

    fun inDetailsEvent(from: EventOfDetails): Int {
        val id = text(from.id)
        val what = inDetailsHappened(from.what)
        FlatInDetailsEvent.startInDetailsEvent(to)
        FlatInDetailsEvent.addId(to, id)
        FlatInDetailsEvent.addAt(to, from.at)
        FlatInDetailsEvent.addWhat(to, what)
        return FlatInDetailsEvent.endInDetailsEvent(to)
    }

    fun inDetailsHappened(from: HappenedOfDetails): Int = when (from) {
        is HappenedOfDetails.Said -> {
            val words = text(from.words.text)
            FlatInDetailsHappened.startInDetailsHappened(to)
            FlatInDetailsHappened.addVariant(to, FlatInDetailsHappenedVariant.Said)
            FlatInDetailsHappened.addWords(to, words)
            FlatInDetailsHappened.endInDetailsHappened(to)
        }
        is HappenedOfDetails.Item -> {
            val text = from.text?.let { text(it.text) } ?: 0
            val lane = from.lane?.let { text(it.text) } ?: 0
            val change = inDetailsItemChange(from.change)
            FlatInDetailsHappened.startInDetailsHappened(to)
            FlatInDetailsHappened.addVariant(to, FlatInDetailsHappenedVariant.Item)
            FlatInDetailsHappened.addText(to, text)
            FlatInDetailsHappened.addLane(to, lane)
            FlatInDetailsHappened.addChange(to, change)
            FlatInDetailsHappened.addBead(to, from.bead.ordinal)
            FlatInDetailsHappened.endInDetailsHappened(to)
        }
        is HappenedOfDetails.LaneAdded -> {
            val title = from.title?.let { text(it.text) } ?: 0
            FlatInDetailsHappened.startInDetailsHappened(to)
            FlatInDetailsHappened.addVariant(to, FlatInDetailsHappenedVariant.LaneAdded)
            FlatInDetailsHappened.addTitle(to, title)
            from.items?.let { present { FlatInDetailsHappened.addItems(to, it) } }
            FlatInDetailsHappened.endInDetailsHappened(to)
        }
        is HappenedOfDetails.LaneRetired -> {
            val title = from.title?.let { text(it.text) } ?: 0
            FlatInDetailsHappened.startInDetailsHappened(to)
            FlatInDetailsHappened.addVariant(to, FlatInDetailsHappenedVariant.LaneRetired)
            FlatInDetailsHappened.addTitle(to, title)
            FlatInDetailsHappened.endInDetailsHappened(to)
        }
    }

    fun inDetailsItemChange(from: ItemChangeOfDetails): Int = when (from) {
        ItemChangeOfDetails.Added -> {
            FlatInDetailsItemChange.startInDetailsItemChange(to)
            FlatInDetailsItemChange.addVariant(to, FlatInDetailsItemChangeVariant.Added)
            FlatInDetailsItemChange.endInDetailsItemChange(to)
        }
        ItemChangeOfDetails.Removed -> {
            FlatInDetailsItemChange.startInDetailsItemChange(to)
            FlatInDetailsItemChange.addVariant(to, FlatInDetailsItemChangeVariant.Removed)
            FlatInDetailsItemChange.endInDetailsItemChange(to)
        }
        ItemChangeOfDetails.Started -> {
            FlatInDetailsItemChange.startInDetailsItemChange(to)
            FlatInDetailsItemChange.addVariant(to, FlatInDetailsItemChangeVariant.Started)
            FlatInDetailsItemChange.endInDetailsItemChange(to)
        }
        ItemChangeOfDetails.Done -> {
            FlatInDetailsItemChange.startInDetailsItemChange(to)
            FlatInDetailsItemChange.addVariant(to, FlatInDetailsItemChangeVariant.Done)
            FlatInDetailsItemChange.endInDetailsItemChange(to)
        }
        ItemChangeOfDetails.Reopened -> {
            FlatInDetailsItemChange.startInDetailsItemChange(to)
            FlatInDetailsItemChange.addVariant(to, FlatInDetailsItemChangeVariant.Reopened)
            FlatInDetailsItemChange.endInDetailsItemChange(to)
        }
        is ItemChangeOfDetails.Waits -> {
            val target = from.target?.let { all.board.target(it) } ?: 0
            FlatInDetailsItemChange.startInDetailsItemChange(to)
            FlatInDetailsItemChange.addVariant(to, FlatInDetailsItemChangeVariant.Waits)
            FlatInDetailsItemChange.addTarget(to, target)
            FlatInDetailsItemChange.endInDetailsItemChange(to)
        }
        ItemChangeOfDetails.PutBack -> {
            FlatInDetailsItemChange.startInDetailsItemChange(to)
            FlatInDetailsItemChange.addVariant(to, FlatInDetailsItemChangeVariant.PutBack)
            FlatInDetailsItemChange.endInDetailsItemChange(to)
        }
        is ItemChangeOfDetails.Other -> {
            val word = text(from.word)
            FlatInDetailsItemChange.startInDetailsItemChange(to)
            FlatInDetailsItemChange.addVariant(to, FlatInDetailsItemChangeVariant.Other)
            FlatInDetailsItemChange.addWord(to, word)
            FlatInDetailsItemChange.endInDetailsItemChange(to)
        }
        ItemChangeOfDetails.Changed -> {
            FlatInDetailsItemChange.startInDetailsItemChange(to)
            FlatInDetailsItemChange.addVariant(to, FlatInDetailsItemChangeVariant.Changed)
            FlatInDetailsItemChange.endInDetailsItemChange(to)
        }
    }

    fun inDetailsKindChoice(from: KindChoiceOfDetails): Int {
        val kind = inDetailsWorkKind(from.kind)
        FlatInDetailsKindChoice.startInDetailsKindChoice(to)
        FlatInDetailsKindChoice.addKind(to, kind)
        from.active?.let { present { FlatInDetailsKindChoice.addActive(to, it) } }
        return FlatInDetailsKindChoice.endInDetailsKindChoice(to)
    }

    fun inDetailsCard(from: CardOfDetails): Int {
        val row = inDetailsWorkRow(from.row)
        val request = inDetailsWholeRequest(from.request)
        val effort = from.effort?.let { text(it) } ?: 0
        val transcript = from.transcript?.let { inDetailsTranscript(it) } ?: 0
        val sessions = places(from.sessions) { inDetailsSession(it) }
        val execution = from.execution?.let { text(it) } ?: 0
        FlatInDetailsCard.startInDetailsCard(to)
        FlatInDetailsCard.addRow(to, row)
        FlatInDetailsCard.addRequest(to, request)
        FlatInDetailsCard.addEffort(to, effort)
        FlatInDetailsCard.addTranscript(to, transcript)
        FlatInDetailsCard.addSessions(to, sessions)
        FlatInDetailsCard.addExecution(to, execution)
        FlatInDetailsCard.addCampaignStep(to, from.campaignStep)
        return FlatInDetailsCard.endInDetailsCard(to)
    }

    fun inDetailsWholeRequest(from: WholeRequestOfDetails): Int = when (from) {
        is WholeRequestOfDetails.Words -> {
            val words = text(from.words.text)
            FlatInDetailsWholeRequest.startInDetailsWholeRequest(to)
            FlatInDetailsWholeRequest.addVariant(to, FlatInDetailsWholeRequestVariant.Words)
            FlatInDetailsWholeRequest.addWords(to, words)
            FlatInDetailsWholeRequest.endInDetailsWholeRequest(to)
        }
        WholeRequestOfDetails.Nothing -> {
            FlatInDetailsWholeRequest.startInDetailsWholeRequest(to)
            FlatInDetailsWholeRequest.addVariant(to, FlatInDetailsWholeRequestVariant.Nothing)
            FlatInDetailsWholeRequest.endInDetailsWholeRequest(to)
        }
        WholeRequestOfDetails.NotRead -> {
            FlatInDetailsWholeRequest.startInDetailsWholeRequest(to)
            FlatInDetailsWholeRequest.addVariant(to, FlatInDetailsWholeRequestVariant.NotRead)
            FlatInDetailsWholeRequest.endInDetailsWholeRequest(to)
        }
        WholeRequestOfDetails.Reading -> {
            FlatInDetailsWholeRequest.startInDetailsWholeRequest(to)
            FlatInDetailsWholeRequest.addVariant(to, FlatInDetailsWholeRequestVariant.Reading)
            FlatInDetailsWholeRequest.endInDetailsWholeRequest(to)
        }
    }

    fun inDetailsSession(from: SessionOfDetails): Int {
        val name = from.name?.let { text(it.text) } ?: 0
        val model = from.model?.let { inDetailsModelName(it) } ?: 0
        val effort = from.effort?.let { text(it) } ?: 0
        val transcript = from.transcript?.let { inDetailsTranscript(it) } ?: 0
        FlatInDetailsSession.startInDetailsSession(to)
        FlatInDetailsSession.addName(to, name)
        FlatInDetailsSession.addModel(to, model)
        FlatInDetailsSession.addEffort(to, effort)
        FlatInDetailsSession.addTranscript(to, transcript)
        return FlatInDetailsSession.endInDetailsSession(to)
    }
}
