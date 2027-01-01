// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.OwnWords
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.details.Card as CardOfDetails
import io.cortexkit.alfonso.bridge.details.ClosedAsk as ClosedAskOfDetails
import io.cortexkit.alfonso.bridge.details.Doing as DoingOfDetails
import io.cortexkit.alfonso.bridge.details.Event as EventOfDetails
import io.cortexkit.alfonso.bridge.details.First as FirstOfDetails
import io.cortexkit.alfonso.bridge.details.Happened as HappenedOfDetails
import io.cortexkit.alfonso.bridge.details.How as HowOfDetails
import io.cortexkit.alfonso.bridge.details.ItemChange as ItemChangeOfDetails
import io.cortexkit.alfonso.bridge.details.KindChoice as KindChoiceOfDetails
import io.cortexkit.alfonso.bridge.details.ModelName as ModelNameOfDetails
import io.cortexkit.alfonso.bridge.details.Older as OlderOfDetails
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
import io.cortexkit.alfonso.bridge.flat.InCausesTrouble as FlatInCausesTrouble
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
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.Target as FlatTarget

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class DetailsReader(private val all: DownReader) {
    private val inDetailsCardRequest = FlatInDetailsWholeRequest()
    private val inDetailsCardRow = FlatInDetailsWorkRow()
    private val inDetailsCardSessions = FlatInDetailsSession()
    private val inDetailsCardTranscript = FlatInDetailsTranscript()
    private val inDetailsClosedAskOutcome = FlatInDetailsOutcome()
    private val inDetailsDoingEndedHow = FlatInDetailsHow()
    private val inDetailsEventWhat = FlatInDetailsHappened()
    private val inDetailsHappenedItemChange = FlatInDetailsItemChange()
    private val inDetailsItemChangeWaitsTarget = FlatTarget()
    private val inDetailsKindChoiceKind = FlatInDetailsWorkKind()
    private val inDetailsSessionModel = FlatInDetailsModelName()
    private val inDetailsSessionTranscript = FlatInDetailsTranscript()
    private val inDetailsWaitRetryWords = FlatInSentencesSentence()
    private val inDetailsWaitingForLaunchNextTry = FlatInDetailsWaitRetry()
    private val inDetailsWaitingForLaunchReasons = FlatInSentencesSentence()
    private val inDetailsWorkKeyKind = FlatInDetailsWorkKind()
    private val inDetailsWorkRowDoing = FlatInDetailsDoing()
    private val inDetailsWorkRowKey = FlatInDetailsWorkKey()
    private val inDetailsWorkRowLaunchWait = FlatInDetailsWaitingForLaunch()
    private val inDetailsWorkRowModel = FlatInDetailsModelName()
    private val inDetailsWorkRowScore = FlatInDetailsScore()
    private val inDetailsWorkRowTime = FlatInDetailsWorkTime()
    private val inDetailsWorkRowTranscript = FlatInDetailsTranscript()
    private val inDetailsWorkRowTrouble = FlatInCausesTrouble()

    fun inDetailsWorkRow(from: FlatInDetailsWorkRow): WorkRowOfDetails = WorkRowOfDetails(
        key = inDetailsWorkKey(from.key(inDetailsWorkRowKey)),
        title = from.title()?.let { OwnWords(it) },
        doing = inDetailsDoing(from.doing(inDetailsWorkRowDoing)),
        failure = from.failure()?.let { OwnWords(it) },
        trouble = from.trouble(inDetailsWorkRowTrouble)?.let { all.causes.inCausesTrouble(it) },
        time = inDetailsWorkTime(from.time(inDetailsWorkRowTime)),
        model = from.model(inDetailsWorkRowModel)?.let { inDetailsModelName(it) },
        score = from.score(inDetailsWorkRowScore)?.let { inDetailsScore(it) },
        below = from.below(),
        of = from.of()?.let { OwnWords(it) },
        transcript = from.transcript(inDetailsWorkRowTranscript)?.let { inDetailsTranscript(it) },
        canOpen = from.canOpen(),
        day = if (from.hasDay()) from.day() else null,
        launchWait = from.launchWait(inDetailsWorkRowLaunchWait)?.let { inDetailsWaitingForLaunch(it) },
    )

    fun inDetailsWorkKey(from: FlatInDetailsWorkKey): WorkKeyOfDetails = WorkKeyOfDetails(
        kind = inDetailsWorkKind(from.kind(inDetailsWorkKeyKind)),
        id = from.id(),
    )

    fun inDetailsWorkKind(from: FlatInDetailsWorkKind): WorkKindOfDetails = when (val variant = from.variant()) {
        FlatInDetailsWorkKindVariant.Mason -> WorkKindOfDetails.Mason
        FlatInDetailsWorkKindVariant.Sidekick -> WorkKindOfDetails.Sidekick
        FlatInDetailsWorkKindVariant.Consult -> WorkKindOfDetails.Consult
        FlatInDetailsWorkKindVariant.Campaign -> WorkKindOfDetails.Campaign
        FlatInDetailsWorkKindVariant.Other -> WorkKindOfDetails.Other(word = from.word())
        else -> throw BadBytes("WorkKindOfDetails $variant")
    }

    fun inDetailsDoing(from: FlatInDetailsDoing): DoingOfDetails = when (val variant = from.variant()) {
        FlatInDetailsDoingVariant.Running -> DoingOfDetails.Running
        FlatInDetailsDoingVariant.WaitsForAnswer -> DoingOfDetails.WaitsForAnswer
        FlatInDetailsDoingVariant.WaitsForResearch -> DoingOfDetails.WaitsForResearch
        FlatInDetailsDoingVariant.WaitsForMoney -> DoingOfDetails.WaitsForMoney(resetsAt = if (from.hasResetsAt()) from.resetsAt() else null)
        FlatInDetailsDoingVariant.Waiting -> DoingOfDetails.Waiting
        FlatInDetailsDoingVariant.Paused -> DoingOfDetails.Paused(reason = from.reason()?.let { OwnWords(it) })
        FlatInDetailsDoingVariant.Ended -> DoingOfDetails.Ended(how = inDetailsHow(from.how(inDetailsDoingEndedHow)))
        FlatInDetailsDoingVariant.Other -> DoingOfDetails.Other(word = from.word())
        FlatInDetailsDoingVariant.Unknown -> DoingOfDetails.Unknown
        else -> throw BadBytes("DoingOfDetails $variant")
    }

    fun inDetailsHow(from: FlatInDetailsHow): HowOfDetails = when (val variant = from.variant()) {
        FlatInDetailsHowVariant.Done -> HowOfDetails.Done
        FlatInDetailsHowVariant.Failed -> HowOfDetails.Failed
        FlatInDetailsHowVariant.Stopped -> HowOfDetails.Stopped
        FlatInDetailsHowVariant.Other -> HowOfDetails.Other(word = from.word())
        else -> throw BadBytes("HowOfDetails $variant")
    }

    fun inDetailsWorkTime(from: FlatInDetailsWorkTime): WorkTimeOfDetails = when (val variant = from.variant()) {
        FlatInDetailsWorkTimeVariant.Since -> WorkTimeOfDetails.Since(since = from.since(), pausedFor = from.pausedFor())
        FlatInDetailsWorkTimeVariant.InState -> WorkTimeOfDetails.InState(since = from.since())
        FlatInDetailsWorkTimeVariant.Took -> WorkTimeOfDetails.Took(time = from.time(), began = from.began(), ended = from.ended())
        FlatInDetailsWorkTimeVariant.Unknown -> WorkTimeOfDetails.Unknown
        else -> throw BadBytes("WorkTimeOfDetails $variant")
    }

    fun inDetailsModelName(from: FlatInDetailsModelName): ModelNameOfDetails = ModelNameOfDetails(
        provider = from.provider(),
        name = from.name(),
    )

    fun inDetailsScore(from: FlatInDetailsScore): ScoreOfDetails = ScoreOfDetails(
        tenths = from.tenths(),
    )

    fun inDetailsTranscript(from: FlatInDetailsTranscript): TranscriptOfDetails = TranscriptOfDetails(
        runner = from.runner(),
        harness = from.harness(),
        session = from.session(),
    )

    fun inDetailsWaitingForLaunch(from: FlatInDetailsWaitingForLaunch): WaitingForLaunchOfDetails = WaitingForLaunchOfDetails(
        reasons = list(from.reasonsLength()) { all.sentences.inSentencesSentence(from.reasons(inDetailsWaitingForLaunchReasons, it)) },
        nextTry = from.nextTry(inDetailsWaitingForLaunchNextTry)?.let { inDetailsWaitRetry(it) },
    )

    fun inDetailsWaitRetry(from: FlatInDetailsWaitRetry): WaitRetryOfDetails = WaitRetryOfDetails(
        at = from.at(),
        words = all.sentences.inSentencesSentence(from.words(inDetailsWaitRetryWords)),
    )

    fun inDetailsClosedAsk(from: FlatInDetailsClosedAsk): ClosedAskOfDetails = ClosedAskOfDetails(
        id = QuestionId(from.id()),
        question = OwnWords(from.question()),
        outcome = inDetailsOutcome(from.outcome(inDetailsClosedAskOutcome)),
        answer = from.answer(),
        closedAt = if (from.hasClosedAt()) from.closedAt() else null,
    )

    fun inDetailsOutcome(from: FlatInDetailsOutcome): OutcomeOfDetails = when (val variant = from.variant()) {
        FlatInDetailsOutcomeVariant.Answered -> OutcomeOfDetails.Answered
        FlatInDetailsOutcomeVariant.Dismissed -> OutcomeOfDetails.Dismissed
        FlatInDetailsOutcomeVariant.Expired -> OutcomeOfDetails.Expired
        FlatInDetailsOutcomeVariant.Other -> OutcomeOfDetails.Other(word = from.word())
        else -> throw BadBytes("OutcomeOfDetails $variant")
    }

    fun inDetailsEvent(from: FlatInDetailsEvent): EventOfDetails = EventOfDetails(
        id = from.id(),
        at = from.at(),
        what = inDetailsHappened(from.what(inDetailsEventWhat)),
    )

    fun inDetailsHappened(from: FlatInDetailsHappened): HappenedOfDetails = when (val variant = from.variant()) {
        FlatInDetailsHappenedVariant.Said -> HappenedOfDetails.Said(words = OwnWords(from.words()))
        FlatInDetailsHappenedVariant.Item -> HappenedOfDetails.Item(
            text = from.text()?.let { OwnWords(it) },
            lane = from.lane()?.let { OwnWords(it) },
            change = inDetailsItemChange(from.change(inDetailsHappenedItemChange)),
            bead = all.board.bead(from.bead()),
        )
        FlatInDetailsHappenedVariant.LaneAdded -> HappenedOfDetails.LaneAdded(
            title = from.title()?.let { OwnWords(it) },
            items = if (from.hasItems()) from.items() else null,
        )
        FlatInDetailsHappenedVariant.LaneRetired -> HappenedOfDetails.LaneRetired(title = from.title()?.let { OwnWords(it) })
        else -> throw BadBytes("HappenedOfDetails $variant")
    }

    fun inDetailsItemChange(from: FlatInDetailsItemChange): ItemChangeOfDetails = when (val variant = from.variant()) {
        FlatInDetailsItemChangeVariant.Added -> ItemChangeOfDetails.Added
        FlatInDetailsItemChangeVariant.Removed -> ItemChangeOfDetails.Removed
        FlatInDetailsItemChangeVariant.Started -> ItemChangeOfDetails.Started
        FlatInDetailsItemChangeVariant.Done -> ItemChangeOfDetails.Done
        FlatInDetailsItemChangeVariant.Reopened -> ItemChangeOfDetails.Reopened
        FlatInDetailsItemChangeVariant.Waits -> ItemChangeOfDetails.Waits(
            target = from.target(inDetailsItemChangeWaitsTarget)?.let { all.board.target(it) },
        )
        FlatInDetailsItemChangeVariant.PutBack -> ItemChangeOfDetails.PutBack
        FlatInDetailsItemChangeVariant.Other -> ItemChangeOfDetails.Other(word = from.word())
        FlatInDetailsItemChangeVariant.Changed -> ItemChangeOfDetails.Changed
        else -> throw BadBytes("ItemChangeOfDetails $variant")
    }

    fun inDetailsFirst(number: Int): FirstOfDetails = FirstOfDetails.entries[number]

    fun inDetailsOlder(number: Int): OlderOfDetails = OlderOfDetails.entries[number]

    fun inDetailsKindChoice(from: FlatInDetailsKindChoice): KindChoiceOfDetails = KindChoiceOfDetails(
        kind = inDetailsWorkKind(from.kind(inDetailsKindChoiceKind)),
        active = if (from.hasActive()) from.active() else null,
    )

    fun inDetailsCard(from: FlatInDetailsCard): CardOfDetails = CardOfDetails(
        row = inDetailsWorkRow(from.row(inDetailsCardRow)),
        request = inDetailsWholeRequest(from.request(inDetailsCardRequest)),
        effort = from.effort(),
        transcript = from.transcript(inDetailsCardTranscript)?.let { inDetailsTranscript(it) },
        sessions = list(from.sessionsLength()) { inDetailsSession(from.sessions(inDetailsCardSessions, it)) },
        execution = from.execution(),
        campaignStep = from.campaignStep(),
    )

    fun inDetailsWholeRequest(from: FlatInDetailsWholeRequest): WholeRequestOfDetails = when (val variant = from.variant()) {
        FlatInDetailsWholeRequestVariant.Words -> WholeRequestOfDetails.Words(words = OwnWords(from.words()))
        FlatInDetailsWholeRequestVariant.Nothing -> WholeRequestOfDetails.Nothing
        FlatInDetailsWholeRequestVariant.NotRead -> WholeRequestOfDetails.NotRead
        FlatInDetailsWholeRequestVariant.Reading -> WholeRequestOfDetails.Reading
        else -> throw BadBytes("WholeRequestOfDetails $variant")
    }

    fun inDetailsSession(from: FlatInDetailsSession): SessionOfDetails = SessionOfDetails(
        name = from.name()?.let { OwnWords(it) },
        model = from.model(inDetailsSessionModel)?.let { inDetailsModelName(it) },
        effort = from.effort(),
        transcript = from.transcript(inDetailsSessionTranscript)?.let { inDetailsTranscript(it) },
    )
}
