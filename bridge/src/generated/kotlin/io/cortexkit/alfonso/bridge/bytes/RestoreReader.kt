// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InCausesTrouble as FlatInCausesTrouble
import io.cortexkit.alfonso.bridge.flat.InRestoreBytes as FlatInRestoreBytes
import io.cortexkit.alfonso.bridge.flat.InRestoreCard as FlatInRestoreCard
import io.cortexkit.alfonso.bridge.flat.InRestorePart as FlatInRestorePart
import io.cortexkit.alfonso.bridge.flat.InRestoreRun as FlatInRestoreRun
import io.cortexkit.alfonso.bridge.flat.InRestoreTask as FlatInRestoreTask
import io.cortexkit.alfonso.bridge.restore.Bytes as BytesOfRestore
import io.cortexkit.alfonso.bridge.restore.Card as CardOfRestore
import io.cortexkit.alfonso.bridge.restore.Notice as NoticeOfRestore
import io.cortexkit.alfonso.bridge.restore.Part as PartOfRestore
import io.cortexkit.alfonso.bridge.restore.PartState as PartStateOfRestore
import io.cortexkit.alfonso.bridge.restore.Phase as PhaseOfRestore
import io.cortexkit.alfonso.bridge.restore.Run as RunOfRestore
import io.cortexkit.alfonso.bridge.restore.State as StateOfRestore
import io.cortexkit.alfonso.bridge.restore.Task as TaskOfRestore

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class RestoreReader(private val all: DownReader) {
    private val inRestoreCardRun = FlatInRestoreRun()
    private val inRestoreCardTodo = FlatInRestoreTask()
    private val inRestorePartTrouble = FlatInCausesTrouble()
    private val inRestoreRunBytes = FlatInRestoreBytes()
    private val inRestoreRunParts = FlatInRestorePart()
    private val inRestoreRunTrouble = FlatInCausesTrouble()
    private val inRestoreTaskCause = FlatInCausesTrouble()

    fun inRestoreCard(from: FlatInRestoreCard): CardOfRestore = CardOfRestore(
        run = from.run(inRestoreCardRun)?.let { inRestoreRun(it) },
        todo = list(from.todoLength()) { inRestoreTask(from.todo(inRestoreCardTodo, it)) },
    )

    fun inRestoreRun(from: FlatInRestoreRun): RunOfRestore = RunOfRestore(
        state = if (from.hasState()) inRestoreState(from.state()) else null,
        phase = if (from.hasPhase()) inRestorePhase(from.phase()) else null,
        stepPart = from.stepPart(),
        undoing = if (from.hasUndoing()) from.undoing() else null,
        bytes = from.bytes(inRestoreRunBytes)?.let { inRestoreBytes(it) },
        alive = if (from.hasAlive()) from.alive() else null,
        changed = if (from.hasChanged()) from.changed() else null,
        lostRemoved = if (from.hasLostRemoved()) from.lostRemoved() else null,
        lostName = from.lostName(),
        lostThisComputer = if (from.hasLostThisComputer()) from.lostThisComputer() else null,
        parts = list(from.partsLength()) { inRestorePart(from.parts(inRestoreRunParts, it)) },
        trouble = from.trouble(inRestoreRunTrouble)?.let { all.causes.inCausesTrouble(it) },
    )

    fun inRestoreState(number: Int): StateOfRestore = StateOfRestore.entries[number]

    fun inRestorePhase(number: Int): PhaseOfRestore = PhaseOfRestore.entries[number]

    fun inRestoreBytes(from: FlatInRestoreBytes): BytesOfRestore = BytesOfRestore(
        done = from.done(),
        total = from.total(),
    )

    fun inRestorePart(from: FlatInRestorePart): PartOfRestore = PartOfRestore(
        id = from.id(),
        name = from.name(),
        state = if (from.hasState()) inRestorePartState(from.state()) else null,
        trouble = from.trouble(inRestorePartTrouble)?.let { all.causes.inCausesTrouble(it) },
    )

    fun inRestorePartState(number: Int): PartStateOfRestore = PartStateOfRestore.entries[number]

    fun inRestoreTask(from: FlatInRestoreTask): TaskOfRestore = TaskOfRestore(
        id = from.id(),
        done = if (from.hasDone()) from.done() else null,
        pending = from.pending(),
        cause = from.cause(inRestoreTaskCause)?.let { all.causes.inCausesTrouble(it) },
    )

    fun inRestoreNotice(number: Int): NoticeOfRestore = NoticeOfRestore.entries[number]
}
