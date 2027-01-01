// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.OwnWords
import io.cortexkit.alfonso.bridge.flat.InDetailsModelName as FlatInDetailsModelName
import io.cortexkit.alfonso.bridge.flat.InDetailsTranscript as FlatInDetailsTranscript
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkTime as FlatInDetailsWorkTime
import io.cortexkit.alfonso.bridge.flat.InRunCard as FlatInRunCard
import io.cortexkit.alfonso.bridge.flat.InRunDetail as FlatInRunDetail
import io.cortexkit.alfonso.bridge.flat.InRunDetailVariant as FlatInRunDetailVariant
import io.cortexkit.alfonso.bridge.flat.InRunGround as FlatInRunGround
import io.cortexkit.alfonso.bridge.flat.InRunLine as FlatInRunLine
import io.cortexkit.alfonso.bridge.flat.InRunOpens as FlatInRunOpens
import io.cortexkit.alfonso.bridge.flat.InRunOpensVariant as FlatInRunOpensVariant
import io.cortexkit.alfonso.bridge.flat.InRunPicture as FlatInRunPicture
import io.cortexkit.alfonso.bridge.flat.InRunPoint as FlatInRunPoint
import io.cortexkit.alfonso.bridge.flat.InRunRect as FlatInRunRect
import io.cortexkit.alfonso.bridge.flat.InRunRunKind as FlatInRunRunKind
import io.cortexkit.alfonso.bridge.flat.InRunRunKindVariant as FlatInRunRunKindVariant
import io.cortexkit.alfonso.bridge.flat.InRunShown as FlatInRunShown
import io.cortexkit.alfonso.bridge.flat.InRunStands as FlatInRunStands
import io.cortexkit.alfonso.bridge.flat.InRunStandsVariant as FlatInRunStandsVariant
import io.cortexkit.alfonso.bridge.flat.InRunStepKind as FlatInRunStepKind
import io.cortexkit.alfonso.bridge.flat.InRunStepKindVariant as FlatInRunStepKindVariant
import io.cortexkit.alfonso.bridge.flat.InRunWhole as FlatInRunWhole
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.run.Card as CardOfRun
import io.cortexkit.alfonso.bridge.run.Detail as DetailOfRun
import io.cortexkit.alfonso.bridge.run.Ground as GroundOfRun
import io.cortexkit.alfonso.bridge.run.Line as LineOfRun
import io.cortexkit.alfonso.bridge.run.Opens as OpensOfRun
import io.cortexkit.alfonso.bridge.run.Over as OverOfRun
import io.cortexkit.alfonso.bridge.run.Picture as PictureOfRun
import io.cortexkit.alfonso.bridge.run.Point as PointOfRun
import io.cortexkit.alfonso.bridge.run.Rect as RectOfRun
import io.cortexkit.alfonso.bridge.run.RunKind as RunKindOfRun
import io.cortexkit.alfonso.bridge.run.Shown as ShownOfRun
import io.cortexkit.alfonso.bridge.run.Stands as StandsOfRun
import io.cortexkit.alfonso.bridge.run.State as StateOfRun
import io.cortexkit.alfonso.bridge.run.StepKind as StepKindOfRun
import io.cortexkit.alfonso.bridge.run.Whole as WholeOfRun
import io.cortexkit.alfonso.bridge.run.Why as WhyOfRun

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class RunReader(private val all: DownReader) {
    private val inRunCardCause = FlatInSentencesSentence()
    private val inRunCardDetail = FlatInRunDetail()
    private val inRunCardKind = FlatInRunStepKind()
    private val inRunCardModel = FlatInDetailsModelName()
    private val inRunCardOpens = FlatInDetailsTranscript()
    private val inRunCardPlace = FlatInRunRect()
    private val inRunCardTime = FlatInDetailsWorkTime()
    private val inRunGroundPlace = FlatInRunRect()
    private val inRunLinePoints = FlatInRunPoint()
    private val inRunPictureCards = FlatInRunCard()
    private val inRunPictureGrounds = FlatInRunGround()
    private val inRunPictureLines = FlatInRunLine()
    private val inRunPictureOpens = FlatInRunOpens()
    private val inRunPictureWhatsRunning = FlatInRunPoint()
    private val inRunShownKind = FlatInRunRunKind()
    private val inRunShownPicture = FlatInRunPicture()
    private val inRunShownWhole = FlatInRunWhole()
    private val inRunWholeTime = FlatInDetailsWorkTime()

    fun inRunStands(from: FlatInRunStands): StandsOfRun = when (val variant = from.variant()) {
        FlatInRunStandsVariant.Good -> StandsOfRun.Good
        FlatInRunStandsVariant.NotRefreshed -> StandsOfRun.NotRefreshed
        FlatInRunStandsVariant.Over -> StandsOfRun.Over(over = inRunOver(from.over()))
        else -> throw BadBytes("StandsOfRun $variant")
    }

    fun inRunOver(number: Int): OverOfRun = OverOfRun.entries[number]

    fun inRunShown(from: FlatInRunShown): ShownOfRun = ShownOfRun(
        kind = inRunRunKind(from.kind(inRunShownKind)),
        title = OwnWords(from.title()),
        whole = inRunWhole(from.whole(inRunShownWhole)),
        picture = inRunPicture(from.picture(inRunShownPicture)),
    )

    fun inRunRunKind(from: FlatInRunRunKind): RunKindOfRun = when (val variant = from.variant()) {
        FlatInRunRunKindVariant.Consult -> RunKindOfRun.Consult
        FlatInRunRunKindVariant.Campaign -> RunKindOfRun.Campaign
        FlatInRunRunKindVariant.Other -> RunKindOfRun.Other(word = from.word())
        else -> throw BadBytes("RunKindOfRun $variant")
    }

    fun inRunWhole(from: FlatInRunWhole): WholeOfRun = WholeOfRun(
        state = inRunState(from.state()),
        time = all.details.inDetailsWorkTime(from.time(inRunWholeTime)),
        done = from.done(),
        paused = from.paused(),
        steps = from.steps(),
        isCut = from.isCut(),
        ofAll = if (from.hasOfAll()) from.ofAll() else null,
    )

    fun inRunState(number: Int): StateOfRun = StateOfRun.entries[number]

    fun inRunPicture(from: FlatInRunPicture): PictureOfRun = PictureOfRun(
        cards = list(from.cardsLength()) { inRunCard(from.cards(inRunPictureCards, it)) },
        lines = list(from.linesLength()) { inRunLine(from.lines(inRunPictureLines, it)) },
        grounds = list(from.groundsLength()) { inRunGround(from.grounds(inRunPictureGrounds, it)) },
        width = from.width(),
        height = from.height(),
        opens = inRunOpens(from.opens(inRunPictureOpens)),
        whatsRunning = list(from.whatsRunningLength()) { inRunPoint(from.whatsRunning(inRunPictureWhatsRunning, it)) },
    )

    fun inRunCard(from: FlatInRunCard): CardOfRun = CardOfRun(
        id = from.id(),
        kind = inRunStepKind(from.kind(inRunCardKind)),
        name = OwnWords(from.name()),
        model = from.model(inRunCardModel)?.let { all.details.inDetailsModelName(it) },
        effort = from.effort(),
        state = inRunState(from.state()),
        time = all.details.inDetailsWorkTime(from.time(inRunCardTime)),
        pausedReason = from.pausedReason()?.let { OwnWords(it) },
        failure = from.failure()?.let { OwnWords(it) },
        cause = from.cause(inRunCardCause)?.let { all.sentences.inSentencesSentence(it) },
        detail = from.detail(inRunCardDetail)?.let { inRunDetail(it) },
        opens = from.opens(inRunCardOpens)?.let { all.details.inDetailsTranscript(it) },
        after = list(from.afterLength()) { from.after(it) },
        ground = if (from.hasGround()) from.ground() else null,
        place = inRunRect(from.place(inRunCardPlace)),
    )

    fun inRunStepKind(from: FlatInRunStepKind): StepKindOfRun = when (val variant = from.variant()) {
        FlatInRunStepKindVariant.Classify -> StepKindOfRun.Classify
        FlatInRunStepKindVariant.Gather -> StepKindOfRun.Gather
        FlatInRunStepKindVariant.Seat -> StepKindOfRun.Seat
        FlatInRunStepKindVariant.Reader -> StepKindOfRun.Reader
        FlatInRunStepKindVariant.Increment -> StepKindOfRun.Increment
        FlatInRunStepKindVariant.Synthesis -> StepKindOfRun.Synthesis
        FlatInRunStepKindVariant.Partition -> StepKindOfRun.Partition
        FlatInRunStepKindVariant.Clarify -> StepKindOfRun.Clarify
        FlatInRunStepKindVariant.Plan -> StepKindOfRun.Plan
        FlatInRunStepKindVariant.Round -> StepKindOfRun.Round
        FlatInRunStepKindVariant.Discussion -> StepKindOfRun.Discussion
        FlatInRunStepKindVariant.Aggregate -> StepKindOfRun.Aggregate
        FlatInRunStepKindVariant.Decision -> StepKindOfRun.Decision
        FlatInRunStepKindVariant.Mint -> StepKindOfRun.Mint
        FlatInRunStepKindVariant.Slice -> StepKindOfRun.Slice
        FlatInRunStepKindVariant.Verify -> StepKindOfRun.Verify
        FlatInRunStepKindVariant.Execution -> StepKindOfRun.Execution
        FlatInRunStepKindVariant.Other -> StepKindOfRun.Other(word = from.word())
        else -> throw BadBytes("StepKindOfRun $variant")
    }

    fun inRunDetail(from: FlatInRunDetail): DetailOfRun = when (val variant = from.variant()) {
        FlatInRunDetailVariant.Replaced -> DetailOfRun.Replaced(why = inRunWhy(from.why()))
        FlatInRunDetailVariant.Words -> DetailOfRun.Words(words = OwnWords(from.words()))
        else -> throw BadBytes("DetailOfRun $variant")
    }

    fun inRunWhy(number: Int): WhyOfRun = WhyOfRun.entries[number]

    fun inRunRect(from: FlatInRunRect): RectOfRun = RectOfRun(
        left = from.left(),
        top = from.top(),
        width = from.width(),
        height = from.height(),
    )

    fun inRunLine(from: FlatInRunLine): LineOfRun = LineOfRun(
        from = from.from(),
        to = from.to(),
        points = list(from.pointsLength()) { inRunPoint(from.points(inRunLinePoints, it)) },
        isDashed = from.isDashed(),
    )

    fun inRunPoint(from: FlatInRunPoint): PointOfRun = PointOfRun(
        x = from.x(),
        y = from.y(),
    )

    fun inRunGround(from: FlatInRunGround): GroundOfRun = GroundOfRun(
        name = OwnWords(from.name()),
        place = inRunRect(from.place(inRunGroundPlace)),
    )

    fun inRunOpens(from: FlatInRunOpens): OpensOfRun = when (val variant = from.variant()) {
        FlatInRunOpensVariant.Card -> OpensOfRun.Card(card = from.card())
        FlatInRunOpensVariant.Top -> OpensOfRun.Top(middle = from.middle())
        else -> throw BadBytes("OpensOfRun $variant")
    }
}
