// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.Sizes
import io.cortexkit.alfonso.bridge.flat.Sizes as FlatSizes

/** Each function puts one value into the buffer and returns its place there. */
internal class PicturesWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun sizes(from: Sizes): Int {
        FlatSizes.startSizes(to)
        FlatSizes.addDock(to, from.dock)
        FlatSizes.addSheet(to, from.sheet)
        FlatSizes.addList(to, from.list)
        FlatSizes.addCall(to, from.call)
        FlatSizes.addLook(to, from.look)
        return FlatSizes.endSizes(to)
    }
}
