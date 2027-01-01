package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OwnWords
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.Rgb
import io.cortexkit.alfonso.bridge.details.ModelName
import io.cortexkit.alfonso.bridge.details.Transcript
import io.cortexkit.alfonso.bridge.details.WorkTime
import io.cortexkit.alfonso.bridge.features.RunPage
import io.cortexkit.alfonso.bridge.features.RunsOn
import io.cortexkit.alfonso.bridge.features.StartedBy
import io.cortexkit.alfonso.bridge.run.Card
import io.cortexkit.alfonso.bridge.run.Line
import io.cortexkit.alfonso.bridge.run.Opens
import io.cortexkit.alfonso.bridge.run.Picture
import io.cortexkit.alfonso.bridge.run.Point
import io.cortexkit.alfonso.bridge.run.Rect
import io.cortexkit.alfonso.bridge.run.RunKind
import io.cortexkit.alfonso.bridge.run.Shown
import io.cortexkit.alfonso.bridge.run.Stands
import io.cortexkit.alfonso.bridge.run.State
import io.cortexkit.alfonso.bridge.run.StepKind
import io.cortexkit.alfonso.bridge.run.Whole

/** A run with made-up steps, because the demo has none. Its twenty rows don't fit on a screen, so that moving and enlarging it can be tried. */
internal object MadeUpRun {
    private const val ROWS = 20
    private const val MINUTE = 60_000L

    fun page(now: Long): RunPage {
        val cards = (0 until ROWS).flatMap { row ->
            val seats = if (row % 2 == 0) 1 else 2
            List(seats) { seat ->
                val state = if (row < 12) State.Done else if (row == 12) State.Running else State.NotStarted
                val time = if (state == State.Done) WorkTime.Took(5 * MINUTE, now - 5 * MINUTE, now) else if (state == State.Running) WorkTime.Since(now - 3 * MINUTE, 0) else WorkTime.Unknown
                val left = if (seats == 1) 89f else seat * 178f
                Card(
                    "$row $seat", StepKind.Seat, OwnWords(if (seats == 1) "Round ${row / 2 + 1}" else "Seat ${seat + 1}"), ModelName(null, "Opus 5.6"), "high", state, time, null, null, null, null,
                    Transcript("", "", ""), emptyList(), null, Rect(left, row * 124f, 164f, 84f),
                )
            }
        }
        val lines = cards.flatMapIndexed { at, card ->
            cards.withIndex().filter { it.value.place.top == card.place.top + 124 }.map { (below, other) ->
                val from = card.place.left + 82
                val to = other.place.left + 82
                val top = card.place.top + 84
                Line(at.toLong(), below.toLong(), listOf(Point(from, top), Point(from, top + 20), Point(to, top + 20), Point(to, top + 40)), false)
            }
        }
        val runs = cards.indexOfFirst { it.state == State.Running }
        val picture = Picture(
            cards, lines, emptyList(), 342f, (ROWS - 1) * 124f + 84, Opens.Card(runs.toLong()), listOf(cards[runs].place.run { Point(left + width / 2, top + height / 2) }),
        )
        val whole = Whole(State.Running, WorkTime.Since(now - 92 * MINUTE, 0), cards.count { it.state == State.Done }.toLong(), 0, cards.size.toLong(), false, null)
        return RunPage(
            RunsOn(ComputerName("home-pc", null), Reach.Answering), StartedBy(FonsoId("made-up"), "Juniper", Face(null, Rgb(0x4f9c8a))), Stands.Good,
            Shown(RunKind.Consult, OwnWords("Which path to recommend"), whole, picture),
        )
    }
}
