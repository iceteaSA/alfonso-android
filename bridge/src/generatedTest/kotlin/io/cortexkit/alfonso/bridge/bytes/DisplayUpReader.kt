// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.display.CallFile as CallFileOfDisplay
import io.cortexkit.alfonso.bridge.display.Opens as OpensOfDisplay
import io.cortexkit.alfonso.bridge.display.Spot as SpotOfDisplay
import io.cortexkit.alfonso.bridge.flat.InDisplayCallFile as FlatInDisplayCallFile
import io.cortexkit.alfonso.bridge.flat.InDisplayOpens as FlatInDisplayOpens
import io.cortexkit.alfonso.bridge.flat.InDisplayOpensVariant as FlatInDisplayOpensVariant
import io.cortexkit.alfonso.bridge.flat.InDisplaySpot as FlatInDisplaySpot

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class DisplayUpReader(private val all: UpReader) {
    private val inDisplayOpensFileFile = FlatInDisplayCallFile()
    private val inDisplayOpensFileSpot = FlatInDisplaySpot()

    fun inDisplayOpens(from: FlatInDisplayOpens): OpensOfDisplay = when (val variant = from.variant()) {
        FlatInDisplayOpensVariant.Question -> OpensOfDisplay.Question(id = from.id())
        FlatInDisplayOpensVariant.Artifact -> OpensOfDisplay.Artifact(id = from.id())
        FlatInDisplayOpensVariant.Work -> OpensOfDisplay.Work(id = from.id())
        FlatInDisplayOpensVariant.Fonso -> OpensOfDisplay.Fonso(id = from.id())
        FlatInDisplayOpensVariant.Shell -> OpensOfDisplay.Shell(id = from.id())
        FlatInDisplayOpensVariant.File -> OpensOfDisplay.File(
            file = inDisplayCallFile(from.file(inDisplayOpensFileFile)),
            spot = from.spot(inDisplayOpensFileSpot)?.let { inDisplaySpot(it) },
        )
        else -> throw BadBytes("OpensOfDisplay $variant")
    }

    fun inDisplayCallFile(from: FlatInDisplayCallFile): CallFileOfDisplay = CallFileOfDisplay(
        path = from.path(),
        computer = from.computer(),
        name = from.name(),
        folder = from.folder(),
    )

    fun inDisplaySpot(from: FlatInDisplaySpot): SpotOfDisplay = SpotOfDisplay(
        line = from.line(),
        found = from.found(),
    )
}
