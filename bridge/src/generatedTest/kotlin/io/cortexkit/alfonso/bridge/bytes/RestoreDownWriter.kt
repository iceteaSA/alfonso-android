// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InRestoreBytes as FlatInRestoreBytes
import io.cortexkit.alfonso.bridge.flat.InRestoreCard as FlatInRestoreCard
import io.cortexkit.alfonso.bridge.flat.InRestorePart as FlatInRestorePart
import io.cortexkit.alfonso.bridge.flat.InRestoreRun as FlatInRestoreRun
import io.cortexkit.alfonso.bridge.flat.InRestoreTask as FlatInRestoreTask
import io.cortexkit.alfonso.bridge.restore.Bytes as BytesOfRestore
import io.cortexkit.alfonso.bridge.restore.Card as CardOfRestore
import io.cortexkit.alfonso.bridge.restore.Part as PartOfRestore
import io.cortexkit.alfonso.bridge.restore.Run as RunOfRestore
import io.cortexkit.alfonso.bridge.restore.Task as TaskOfRestore

/** Each function puts one value into the buffer and returns its place there. */
internal class RestoreDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inRestoreCard(from: CardOfRestore): Int {
        val run = from.run?.let { inRestoreRun(it) } ?: 0
        val todo = places(from.todo) { inRestoreTask(it) }
        FlatInRestoreCard.startInRestoreCard(to)
        FlatInRestoreCard.addRun(to, run)
        FlatInRestoreCard.addTodo(to, todo)
        return FlatInRestoreCard.endInRestoreCard(to)
    }

    fun inRestoreRun(from: RunOfRestore): Int {
        val stepPart = from.stepPart?.let { text(it) } ?: 0
        val bytes = from.bytes?.let { inRestoreBytes(it) } ?: 0
        val lostName = from.lostName?.let { text(it) } ?: 0
        val parts = places(from.parts) { inRestorePart(it) }
        val trouble = from.trouble?.let { all.causes.inCausesTrouble(it) } ?: 0
        FlatInRestoreRun.startInRestoreRun(to)
        from.state?.let { present { FlatInRestoreRun.addState(to, it.ordinal) } }
        from.phase?.let { present { FlatInRestoreRun.addPhase(to, it.ordinal) } }
        FlatInRestoreRun.addStepPart(to, stepPart)
        from.undoing?.let { present { FlatInRestoreRun.addUndoing(to, it) } }
        FlatInRestoreRun.addBytes(to, bytes)
        from.alive?.let { present { FlatInRestoreRun.addAlive(to, it) } }
        from.changed?.let { present { FlatInRestoreRun.addChanged(to, it) } }
        from.lostRemoved?.let { present { FlatInRestoreRun.addLostRemoved(to, it) } }
        FlatInRestoreRun.addLostName(to, lostName)
        from.lostThisComputer?.let { present { FlatInRestoreRun.addLostThisComputer(to, it) } }
        FlatInRestoreRun.addParts(to, parts)
        FlatInRestoreRun.addTrouble(to, trouble)
        return FlatInRestoreRun.endInRestoreRun(to)
    }

    fun inRestoreBytes(from: BytesOfRestore): Int {
        FlatInRestoreBytes.startInRestoreBytes(to)
        FlatInRestoreBytes.addDone(to, from.done)
        FlatInRestoreBytes.addTotal(to, from.total)
        return FlatInRestoreBytes.endInRestoreBytes(to)
    }

    fun inRestorePart(from: PartOfRestore): Int {
        val id = from.id?.let { text(it) } ?: 0
        val name = from.name?.let { text(it) } ?: 0
        val trouble = from.trouble?.let { all.causes.inCausesTrouble(it) } ?: 0
        FlatInRestorePart.startInRestorePart(to)
        FlatInRestorePart.addId(to, id)
        FlatInRestorePart.addName(to, name)
        from.state?.let { present { FlatInRestorePart.addState(to, it.ordinal) } }
        FlatInRestorePart.addTrouble(to, trouble)
        return FlatInRestorePart.endInRestorePart(to)
    }

    fun inRestoreTask(from: TaskOfRestore): Int {
        val id = from.id?.let { text(it) } ?: 0
        val cause = from.cause?.let { all.causes.inCausesTrouble(it) } ?: 0
        FlatInRestoreTask.startInRestoreTask(to)
        FlatInRestoreTask.addId(to, id)
        from.done?.let { present { FlatInRestoreTask.addDone(to, it) } }
        FlatInRestoreTask.addPending(to, from.pending)
        FlatInRestoreTask.addCause(to, cause)
        return FlatInRestoreTask.endInRestoreTask(to)
    }
}
