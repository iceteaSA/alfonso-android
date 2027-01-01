// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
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
import io.cortexkit.alfonso.bridge.run.Card as CardOfRun
import io.cortexkit.alfonso.bridge.run.Detail as DetailOfRun
import io.cortexkit.alfonso.bridge.run.Ground as GroundOfRun
import io.cortexkit.alfonso.bridge.run.Line as LineOfRun
import io.cortexkit.alfonso.bridge.run.Opens as OpensOfRun
import io.cortexkit.alfonso.bridge.run.Picture as PictureOfRun
import io.cortexkit.alfonso.bridge.run.Point as PointOfRun
import io.cortexkit.alfonso.bridge.run.Rect as RectOfRun
import io.cortexkit.alfonso.bridge.run.RunKind as RunKindOfRun
import io.cortexkit.alfonso.bridge.run.Shown as ShownOfRun
import io.cortexkit.alfonso.bridge.run.Stands as StandsOfRun
import io.cortexkit.alfonso.bridge.run.StepKind as StepKindOfRun
import io.cortexkit.alfonso.bridge.run.Whole as WholeOfRun

/** Each function puts one value into the buffer and returns its place there. */
internal class RunDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inRunStands(from: StandsOfRun): Int = when (from) {
        StandsOfRun.Good -> {
            FlatInRunStands.startInRunStands(to)
            FlatInRunStands.addVariant(to, FlatInRunStandsVariant.Good)
            FlatInRunStands.endInRunStands(to)
        }
        StandsOfRun.NotRefreshed -> {
            FlatInRunStands.startInRunStands(to)
            FlatInRunStands.addVariant(to, FlatInRunStandsVariant.NotRefreshed)
            FlatInRunStands.endInRunStands(to)
        }
        is StandsOfRun.Over -> {
            FlatInRunStands.startInRunStands(to)
            FlatInRunStands.addVariant(to, FlatInRunStandsVariant.Over)
            FlatInRunStands.addOver(to, from.over.ordinal)
            FlatInRunStands.endInRunStands(to)
        }
    }

    fun inRunShown(from: ShownOfRun): Int {
        val kind = inRunRunKind(from.kind)
        val title = text(from.title.text)
        val whole = inRunWhole(from.whole)
        val picture = inRunPicture(from.picture)
        FlatInRunShown.startInRunShown(to)
        FlatInRunShown.addKind(to, kind)
        FlatInRunShown.addTitle(to, title)
        FlatInRunShown.addWhole(to, whole)
        FlatInRunShown.addPicture(to, picture)
        return FlatInRunShown.endInRunShown(to)
    }

    fun inRunRunKind(from: RunKindOfRun): Int = when (from) {
        RunKindOfRun.Consult -> {
            FlatInRunRunKind.startInRunRunKind(to)
            FlatInRunRunKind.addVariant(to, FlatInRunRunKindVariant.Consult)
            FlatInRunRunKind.endInRunRunKind(to)
        }
        RunKindOfRun.Campaign -> {
            FlatInRunRunKind.startInRunRunKind(to)
            FlatInRunRunKind.addVariant(to, FlatInRunRunKindVariant.Campaign)
            FlatInRunRunKind.endInRunRunKind(to)
        }
        is RunKindOfRun.Other -> {
            val word = text(from.word)
            FlatInRunRunKind.startInRunRunKind(to)
            FlatInRunRunKind.addVariant(to, FlatInRunRunKindVariant.Other)
            FlatInRunRunKind.addWord(to, word)
            FlatInRunRunKind.endInRunRunKind(to)
        }
    }

    fun inRunWhole(from: WholeOfRun): Int {
        val time = all.details.inDetailsWorkTime(from.time)
        FlatInRunWhole.startInRunWhole(to)
        FlatInRunWhole.addState(to, from.state.ordinal)
        FlatInRunWhole.addTime(to, time)
        FlatInRunWhole.addDone(to, from.done)
        FlatInRunWhole.addPaused(to, from.paused)
        FlatInRunWhole.addSteps(to, from.steps)
        FlatInRunWhole.addIsCut(to, from.isCut)
        from.ofAll?.let { present { FlatInRunWhole.addOfAll(to, it) } }
        return FlatInRunWhole.endInRunWhole(to)
    }

    fun inRunPicture(from: PictureOfRun): Int {
        val cards = places(from.cards) { inRunCard(it) }
        val lines = places(from.lines) { inRunLine(it) }
        val grounds = places(from.grounds) { inRunGround(it) }
        val opens = inRunOpens(from.opens)
        val whatsRunning = places(from.whatsRunning) { inRunPoint(it) }
        FlatInRunPicture.startInRunPicture(to)
        FlatInRunPicture.addCards(to, cards)
        FlatInRunPicture.addLines(to, lines)
        FlatInRunPicture.addGrounds(to, grounds)
        FlatInRunPicture.addWidth(to, from.width)
        FlatInRunPicture.addHeight(to, from.height)
        FlatInRunPicture.addOpens(to, opens)
        FlatInRunPicture.addWhatsRunning(to, whatsRunning)
        return FlatInRunPicture.endInRunPicture(to)
    }

    fun inRunCard(from: CardOfRun): Int {
        val id = text(from.id)
        val kind = inRunStepKind(from.kind)
        val name = text(from.name.text)
        val model = from.model?.let { all.details.inDetailsModelName(it) } ?: 0
        val effort = from.effort?.let { text(it) } ?: 0
        val time = all.details.inDetailsWorkTime(from.time)
        val pausedReason = from.pausedReason?.let { text(it.text) } ?: 0
        val failure = from.failure?.let { text(it.text) } ?: 0
        val cause = from.cause?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val detail = from.detail?.let { inRunDetail(it) } ?: 0
        val opens = from.opens?.let { all.details.inDetailsTranscript(it) } ?: 0
        val after = smallNumbers(from.after)
        val place = inRunRect(from.place)
        FlatInRunCard.startInRunCard(to)
        FlatInRunCard.addId(to, id)
        FlatInRunCard.addKind(to, kind)
        FlatInRunCard.addName(to, name)
        FlatInRunCard.addModel(to, model)
        FlatInRunCard.addEffort(to, effort)
        FlatInRunCard.addState(to, from.state.ordinal)
        FlatInRunCard.addTime(to, time)
        FlatInRunCard.addPausedReason(to, pausedReason)
        FlatInRunCard.addFailure(to, failure)
        FlatInRunCard.addCause(to, cause)
        FlatInRunCard.addDetail(to, detail)
        FlatInRunCard.addOpens(to, opens)
        FlatInRunCard.addAfter(to, after)
        from.ground?.let { present { FlatInRunCard.addGround(to, it) } }
        FlatInRunCard.addPlace(to, place)
        return FlatInRunCard.endInRunCard(to)
    }

    fun inRunStepKind(from: StepKindOfRun): Int = when (from) {
        StepKindOfRun.Classify -> {
            FlatInRunStepKind.startInRunStepKind(to)
            FlatInRunStepKind.addVariant(to, FlatInRunStepKindVariant.Classify)
            FlatInRunStepKind.endInRunStepKind(to)
        }
        StepKindOfRun.Gather -> {
            FlatInRunStepKind.startInRunStepKind(to)
            FlatInRunStepKind.addVariant(to, FlatInRunStepKindVariant.Gather)
            FlatInRunStepKind.endInRunStepKind(to)
        }
        StepKindOfRun.Seat -> {
            FlatInRunStepKind.startInRunStepKind(to)
            FlatInRunStepKind.addVariant(to, FlatInRunStepKindVariant.Seat)
            FlatInRunStepKind.endInRunStepKind(to)
        }
        StepKindOfRun.Reader -> {
            FlatInRunStepKind.startInRunStepKind(to)
            FlatInRunStepKind.addVariant(to, FlatInRunStepKindVariant.Reader)
            FlatInRunStepKind.endInRunStepKind(to)
        }
        StepKindOfRun.Increment -> {
            FlatInRunStepKind.startInRunStepKind(to)
            FlatInRunStepKind.addVariant(to, FlatInRunStepKindVariant.Increment)
            FlatInRunStepKind.endInRunStepKind(to)
        }
        StepKindOfRun.Synthesis -> {
            FlatInRunStepKind.startInRunStepKind(to)
            FlatInRunStepKind.addVariant(to, FlatInRunStepKindVariant.Synthesis)
            FlatInRunStepKind.endInRunStepKind(to)
        }
        StepKindOfRun.Partition -> {
            FlatInRunStepKind.startInRunStepKind(to)
            FlatInRunStepKind.addVariant(to, FlatInRunStepKindVariant.Partition)
            FlatInRunStepKind.endInRunStepKind(to)
        }
        StepKindOfRun.Clarify -> {
            FlatInRunStepKind.startInRunStepKind(to)
            FlatInRunStepKind.addVariant(to, FlatInRunStepKindVariant.Clarify)
            FlatInRunStepKind.endInRunStepKind(to)
        }
        StepKindOfRun.Plan -> {
            FlatInRunStepKind.startInRunStepKind(to)
            FlatInRunStepKind.addVariant(to, FlatInRunStepKindVariant.Plan)
            FlatInRunStepKind.endInRunStepKind(to)
        }
        StepKindOfRun.Round -> {
            FlatInRunStepKind.startInRunStepKind(to)
            FlatInRunStepKind.addVariant(to, FlatInRunStepKindVariant.Round)
            FlatInRunStepKind.endInRunStepKind(to)
        }
        StepKindOfRun.Discussion -> {
            FlatInRunStepKind.startInRunStepKind(to)
            FlatInRunStepKind.addVariant(to, FlatInRunStepKindVariant.Discussion)
            FlatInRunStepKind.endInRunStepKind(to)
        }
        StepKindOfRun.Aggregate -> {
            FlatInRunStepKind.startInRunStepKind(to)
            FlatInRunStepKind.addVariant(to, FlatInRunStepKindVariant.Aggregate)
            FlatInRunStepKind.endInRunStepKind(to)
        }
        StepKindOfRun.Decision -> {
            FlatInRunStepKind.startInRunStepKind(to)
            FlatInRunStepKind.addVariant(to, FlatInRunStepKindVariant.Decision)
            FlatInRunStepKind.endInRunStepKind(to)
        }
        StepKindOfRun.Mint -> {
            FlatInRunStepKind.startInRunStepKind(to)
            FlatInRunStepKind.addVariant(to, FlatInRunStepKindVariant.Mint)
            FlatInRunStepKind.endInRunStepKind(to)
        }
        StepKindOfRun.Slice -> {
            FlatInRunStepKind.startInRunStepKind(to)
            FlatInRunStepKind.addVariant(to, FlatInRunStepKindVariant.Slice)
            FlatInRunStepKind.endInRunStepKind(to)
        }
        StepKindOfRun.Verify -> {
            FlatInRunStepKind.startInRunStepKind(to)
            FlatInRunStepKind.addVariant(to, FlatInRunStepKindVariant.Verify)
            FlatInRunStepKind.endInRunStepKind(to)
        }
        StepKindOfRun.Execution -> {
            FlatInRunStepKind.startInRunStepKind(to)
            FlatInRunStepKind.addVariant(to, FlatInRunStepKindVariant.Execution)
            FlatInRunStepKind.endInRunStepKind(to)
        }
        is StepKindOfRun.Other -> {
            val word = text(from.word)
            FlatInRunStepKind.startInRunStepKind(to)
            FlatInRunStepKind.addVariant(to, FlatInRunStepKindVariant.Other)
            FlatInRunStepKind.addWord(to, word)
            FlatInRunStepKind.endInRunStepKind(to)
        }
    }

    fun inRunDetail(from: DetailOfRun): Int = when (from) {
        is DetailOfRun.Replaced -> {
            FlatInRunDetail.startInRunDetail(to)
            FlatInRunDetail.addVariant(to, FlatInRunDetailVariant.Replaced)
            FlatInRunDetail.addWhy(to, from.why.ordinal)
            FlatInRunDetail.endInRunDetail(to)
        }
        is DetailOfRun.Words -> {
            val words = text(from.words.text)
            FlatInRunDetail.startInRunDetail(to)
            FlatInRunDetail.addVariant(to, FlatInRunDetailVariant.Words)
            FlatInRunDetail.addWords(to, words)
            FlatInRunDetail.endInRunDetail(to)
        }
    }

    fun inRunRect(from: RectOfRun): Int {
        FlatInRunRect.startInRunRect(to)
        FlatInRunRect.addLeft(to, from.left)
        FlatInRunRect.addTop(to, from.top)
        FlatInRunRect.addWidth(to, from.width)
        FlatInRunRect.addHeight(to, from.height)
        return FlatInRunRect.endInRunRect(to)
    }

    fun inRunLine(from: LineOfRun): Int {
        val points = places(from.points) { inRunPoint(it) }
        FlatInRunLine.startInRunLine(to)
        FlatInRunLine.addFrom(to, from.from)
        FlatInRunLine.addTo(to, from.to)
        FlatInRunLine.addPoints(to, points)
        FlatInRunLine.addIsDashed(to, from.isDashed)
        return FlatInRunLine.endInRunLine(to)
    }

    fun inRunPoint(from: PointOfRun): Int {
        FlatInRunPoint.startInRunPoint(to)
        FlatInRunPoint.addX(to, from.x)
        FlatInRunPoint.addY(to, from.y)
        return FlatInRunPoint.endInRunPoint(to)
    }

    fun inRunGround(from: GroundOfRun): Int {
        val name = text(from.name.text)
        val place = inRunRect(from.place)
        FlatInRunGround.startInRunGround(to)
        FlatInRunGround.addName(to, name)
        FlatInRunGround.addPlace(to, place)
        return FlatInRunGround.endInRunGround(to)
    }

    fun inRunOpens(from: OpensOfRun): Int = when (from) {
        is OpensOfRun.Card -> {
            FlatInRunOpens.startInRunOpens(to)
            FlatInRunOpens.addVariant(to, FlatInRunOpensVariant.Card)
            FlatInRunOpens.addCard(to, from.card)
            FlatInRunOpens.endInRunOpens(to)
        }
        is OpensOfRun.Top -> {
            FlatInRunOpens.startInRunOpens(to)
            FlatInRunOpens.addVariant(to, FlatInRunOpensVariant.Top)
            FlatInRunOpens.addMiddle(to, from.middle)
            FlatInRunOpens.endInRunOpens(to)
        }
    }
}
