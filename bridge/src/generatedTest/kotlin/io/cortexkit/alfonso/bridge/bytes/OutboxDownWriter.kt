// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InOutboxFileTrouble as FlatInOutboxFileTrouble
import io.cortexkit.alfonso.bridge.flat.InOutboxFileTroubleVariant as FlatInOutboxFileTroubleVariant
import io.cortexkit.alfonso.bridge.flat.InOutboxRequestTooLong as FlatInOutboxRequestTooLong
import io.cortexkit.alfonso.bridge.outbox.FileTrouble as FileTroubleOfOutbox
import io.cortexkit.alfonso.bridge.outbox.RequestTooLong as RequestTooLongOfOutbox

/** Each function puts one value into the buffer and returns its place there. */
internal class OutboxDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inOutboxFileTrouble(from: FileTroubleOfOutbox): Int = when (from) {
        is FileTroubleOfOutbox.TooLarge -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.TooLarge)
            from.limit?.let { present { FlatInOutboxFileTrouble.addLimit(to, it) } }
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        FileTroubleOfOutbox.NoSpace -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.NoSpace)
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        FileTroubleOfOutbox.NotTaken -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.NotTaken)
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        FileTroubleOfOutbox.Damaged -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.Damaged)
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        FileTroubleOfOutbox.Lost -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.Lost)
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        FileTroubleOfOutbox.NotPermitted -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.NotPermitted)
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        FileTroubleOfOutbox.FolderChanged -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.FolderChanged)
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        FileTroubleOfOutbox.FolderUnsafe -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.FolderUnsafe)
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        FileTroubleOfOutbox.NotOnThisDevice -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.NotOnThisDevice)
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        FileTroubleOfOutbox.TooMany -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.TooMany)
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
        is FileTroubleOfOutbox.TooLargeTogether -> {
            FlatInOutboxFileTrouble.startInOutboxFileTrouble(to)
            FlatInOutboxFileTrouble.addVariant(to, FlatInOutboxFileTroubleVariant.TooLargeTogether)
            from.limit?.let { present { FlatInOutboxFileTrouble.addLimit(to, it) } }
            FlatInOutboxFileTrouble.endInOutboxFileTrouble(to)
        }
    }

    fun inOutboxRequestTooLong(from: RequestTooLongOfOutbox): Int {
        FlatInOutboxRequestTooLong.startInOutboxRequestTooLong(to)
        FlatInOutboxRequestTooLong.addBytes(to, from.bytes)
        FlatInOutboxRequestTooLong.addMaxBytes(to, from.maxBytes)
        return FlatInOutboxRequestTooLong.endInOutboxRequestTooLong(to)
    }
}
