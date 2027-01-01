// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InOutboxFileTrouble as FlatInOutboxFileTrouble
import io.cortexkit.alfonso.bridge.flat.InOutboxFileTroubleVariant as FlatInOutboxFileTroubleVariant
import io.cortexkit.alfonso.bridge.flat.InOutboxRequestTooLong as FlatInOutboxRequestTooLong
import io.cortexkit.alfonso.bridge.outbox.Command as CommandOfOutbox
import io.cortexkit.alfonso.bridge.outbox.FileTrouble as FileTroubleOfOutbox
import io.cortexkit.alfonso.bridge.outbox.RequestTooLong as RequestTooLongOfOutbox
import io.cortexkit.alfonso.bridge.outbox.TakingBack as TakingBackOfOutbox

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class OutboxReader(private val all: DownReader) {

    fun inOutboxFileTrouble(from: FlatInOutboxFileTrouble): FileTroubleOfOutbox = when (val variant = from.variant()) {
        FlatInOutboxFileTroubleVariant.TooLarge -> FileTroubleOfOutbox.TooLarge(limit = if (from.hasLimit()) from.limit() else null)
        FlatInOutboxFileTroubleVariant.NoSpace -> FileTroubleOfOutbox.NoSpace
        FlatInOutboxFileTroubleVariant.NotTaken -> FileTroubleOfOutbox.NotTaken
        FlatInOutboxFileTroubleVariant.Damaged -> FileTroubleOfOutbox.Damaged
        FlatInOutboxFileTroubleVariant.Lost -> FileTroubleOfOutbox.Lost
        FlatInOutboxFileTroubleVariant.NotPermitted -> FileTroubleOfOutbox.NotPermitted
        FlatInOutboxFileTroubleVariant.FolderChanged -> FileTroubleOfOutbox.FolderChanged
        FlatInOutboxFileTroubleVariant.FolderUnsafe -> FileTroubleOfOutbox.FolderUnsafe
        FlatInOutboxFileTroubleVariant.NotOnThisDevice -> FileTroubleOfOutbox.NotOnThisDevice
        FlatInOutboxFileTroubleVariant.TooMany -> FileTroubleOfOutbox.TooMany
        FlatInOutboxFileTroubleVariant.TooLargeTogether -> FileTroubleOfOutbox.TooLargeTogether(limit = if (from.hasLimit()) from.limit() else null)
        else -> throw BadBytes("FileTroubleOfOutbox $variant")
    }

    fun inOutboxRequestTooLong(from: FlatInOutboxRequestTooLong): RequestTooLongOfOutbox = RequestTooLongOfOutbox(
        bytes = from.bytes(),
        maxBytes = from.maxBytes(),
    )

    fun inOutboxCommand(number: Int): CommandOfOutbox = CommandOfOutbox.entries[number]

    fun inOutboxTakingBack(number: Int): TakingBackOfOutbox = TakingBackOfOutbox.entries[number]
}
