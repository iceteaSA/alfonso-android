// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.display.CallFile as CallFileOfDisplay
import io.cortexkit.alfonso.bridge.display.Opens as OpensOfDisplay
import io.cortexkit.alfonso.bridge.display.Spot as SpotOfDisplay
import io.cortexkit.alfonso.bridge.flat.InDisplayCallFile as FlatInDisplayCallFile
import io.cortexkit.alfonso.bridge.flat.InDisplayOpens as FlatInDisplayOpens
import io.cortexkit.alfonso.bridge.flat.InDisplayOpensVariant as FlatInDisplayOpensVariant
import io.cortexkit.alfonso.bridge.flat.InDisplaySpot as FlatInDisplaySpot

/** Each function puts one value into the buffer and returns its place there. */
internal class DisplayWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inDisplayOpens(from: OpensOfDisplay): Int = when (from) {
        is OpensOfDisplay.Question -> {
            val id = text(from.id)
            FlatInDisplayOpens.startInDisplayOpens(to)
            FlatInDisplayOpens.addVariant(to, FlatInDisplayOpensVariant.Question)
            FlatInDisplayOpens.addId(to, id)
            FlatInDisplayOpens.endInDisplayOpens(to)
        }
        is OpensOfDisplay.Artifact -> {
            val id = text(from.id)
            FlatInDisplayOpens.startInDisplayOpens(to)
            FlatInDisplayOpens.addVariant(to, FlatInDisplayOpensVariant.Artifact)
            FlatInDisplayOpens.addId(to, id)
            FlatInDisplayOpens.endInDisplayOpens(to)
        }
        is OpensOfDisplay.Work -> {
            val id = text(from.id)
            FlatInDisplayOpens.startInDisplayOpens(to)
            FlatInDisplayOpens.addVariant(to, FlatInDisplayOpensVariant.Work)
            FlatInDisplayOpens.addId(to, id)
            FlatInDisplayOpens.endInDisplayOpens(to)
        }
        is OpensOfDisplay.Fonso -> {
            val id = text(from.id)
            FlatInDisplayOpens.startInDisplayOpens(to)
            FlatInDisplayOpens.addVariant(to, FlatInDisplayOpensVariant.Fonso)
            FlatInDisplayOpens.addId(to, id)
            FlatInDisplayOpens.endInDisplayOpens(to)
        }
        is OpensOfDisplay.Shell -> {
            val id = text(from.id)
            FlatInDisplayOpens.startInDisplayOpens(to)
            FlatInDisplayOpens.addVariant(to, FlatInDisplayOpensVariant.Shell)
            FlatInDisplayOpens.addId(to, id)
            FlatInDisplayOpens.endInDisplayOpens(to)
        }
        is OpensOfDisplay.File -> {
            val file = inDisplayCallFile(from.file)
            val spot = from.spot?.let { inDisplaySpot(it) } ?: 0
            FlatInDisplayOpens.startInDisplayOpens(to)
            FlatInDisplayOpens.addVariant(to, FlatInDisplayOpensVariant.File)
            FlatInDisplayOpens.addFile(to, file)
            FlatInDisplayOpens.addSpot(to, spot)
            FlatInDisplayOpens.endInDisplayOpens(to)
        }
    }

    fun inDisplayCallFile(from: CallFileOfDisplay): Int {
        val path = text(from.path)
        val computer = text(from.computer)
        val name = text(from.name)
        val folder = text(from.folder)
        FlatInDisplayCallFile.startInDisplayCallFile(to)
        FlatInDisplayCallFile.addPath(to, path)
        FlatInDisplayCallFile.addComputer(to, computer)
        FlatInDisplayCallFile.addName(to, name)
        FlatInDisplayCallFile.addFolder(to, folder)
        return FlatInDisplayCallFile.endInDisplayCallFile(to)
    }

    fun inDisplaySpot(from: SpotOfDisplay): Int {
        val found = from.found?.let { text(it) } ?: 0
        FlatInDisplaySpot.startInDisplaySpot(to)
        FlatInDisplaySpot.addLine(to, from.line)
        FlatInDisplaySpot.addFound(to, found)
        return FlatInDisplaySpot.endInDisplaySpot(to)
    }
}
