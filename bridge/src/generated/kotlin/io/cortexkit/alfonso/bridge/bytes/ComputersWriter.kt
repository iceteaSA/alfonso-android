// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.computers.At as AtOfComputers
import io.cortexkit.alfonso.bridge.flat.InComputersAt as FlatInComputersAt
import io.cortexkit.alfonso.bridge.flat.InComputersAtVariant as FlatInComputersAtVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class ComputersWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inComputersAt(from: AtOfComputers): Int = when (from) {
        AtOfComputers.List -> {
            FlatInComputersAt.startInComputersAt(to)
            FlatInComputersAt.addVariant(to, FlatInComputersAtVariant.List)
            FlatInComputersAt.endInComputersAt(to)
        }
        is AtOfComputers.Computer -> {
            val computer = text(from.computer.text)
            FlatInComputersAt.startInComputersAt(to)
            FlatInComputersAt.addVariant(to, FlatInComputersAtVariant.Computer)
            FlatInComputersAt.addComputer(to, computer)
            FlatInComputersAt.endInComputersAt(to)
        }
        is AtOfComputers.Parts -> {
            val computer = text(from.computer.text)
            FlatInComputersAt.startInComputersAt(to)
            FlatInComputersAt.addVariant(to, FlatInComputersAtVariant.Parts)
            FlatInComputersAt.addComputer(to, computer)
            FlatInComputersAt.endInComputersAt(to)
        }
        AtOfComputers.Updates -> {
            FlatInComputersAt.startInComputersAt(to)
            FlatInComputersAt.addVariant(to, FlatInComputersAtVariant.Updates)
            FlatInComputersAt.endInComputersAt(to)
        }
    }
}
