// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.Sizes
import io.cortexkit.alfonso.bridge.flat.Sizes as FlatSizes

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class PicturesUpReader(private val all: UpReader) {

    fun sizes(from: FlatSizes): Sizes = Sizes(
        dock = from.dock(),
        sheet = from.sheet(),
        list = from.list(),
        call = from.call(),
        look = from.look(),
    )
}
