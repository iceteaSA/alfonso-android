// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.Arrived
import io.cortexkit.alfonso.bridge.Came
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.Opening
import io.cortexkit.alfonso.bridge.flat.Arrived as FlatArrived
import io.cortexkit.alfonso.bridge.flat.Came as FlatCame
import io.cortexkit.alfonso.bridge.flat.CameVariant as FlatCameVariant
import io.cortexkit.alfonso.bridge.flat.Config as FlatConfig
import io.cortexkit.alfonso.bridge.flat.InFeaturesInput as FlatInFeaturesInput
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpen as FlatInFeaturesOpen
import io.cortexkit.alfonso.bridge.flat.OnFeature as FlatOnFeature
import io.cortexkit.alfonso.bridge.flat.OnFeatureVariant as FlatOnFeatureVariant
import io.cortexkit.alfonso.bridge.flat.Opening as FlatOpening
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndText as FlatPairOfTextAndText
import io.cortexkit.alfonso.bridge.flat.WaitsKey as FlatWaitsKey

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class BytesUpReader(private val all: UpReader) {
    private val arrivedWhat = FlatCame()
    private val cameMessageFields = FlatPairOfTextAndText()
    private val onFeatureInputInput = FlatInFeaturesInput()
    private val onFeatureOpenPage = FlatInFeaturesOpen()
    private val onFeatureWaitsWaits = FlatWaitsKey()
    private val openingConfig = FlatConfig()

    fun opening(from: FlatOpening): Opening = Opening(
        config = all.core.config(from.config(openingConfig)),
        alertsFolder = from.alertsFolder(),
        world = from.world(),
    )

    fun onFeature(from: FlatOnFeature): OnFeature = when (val variant = from.variant()) {
        FlatOnFeatureVariant.Open -> OnFeature.Open(page = all.features.inFeaturesOpen(from.page(onFeatureOpenPage)))
        FlatOnFeatureVariant.Waits -> OnFeature.Waits(waits = all.views.waitsKey(from.waits(onFeatureWaitsWaits)))
        FlatOnFeatureVariant.Input -> OnFeature.Input(
            page = from.inputPage(),
            input = all.features.inFeaturesInput(from.input(onFeatureInputInput)),
        )
        FlatOnFeatureVariant.Close -> OnFeature.Close(page = from.closePage())
        FlatOnFeatureVariant.OnTop -> OnFeature.OnTop(page = if (from.hasOnTopPage()) from.onTopPage() else null)
        FlatOnFeatureVariant.Restored -> OnFeature.Restored
        else -> throw BadBytes("OnFeature $variant")
    }

    fun arrived(from: FlatArrived): Arrived = Arrived(
        what = came(from.what(arrivedWhat)),
        onScreen = list(from.onScreenLength()) { from.onScreen(it) },
        language = from.language(),
    )

    fun came(from: FlatCame): Came = when (val variant = from.variant()) {
        FlatCameVariant.Message -> Came.Message(
            fields = list(from.fieldsLength()) { pairOfTextAndText(from.fields(cameMessageFields, it)) },
        )
        FlatCameVariant.Dropped -> Came.Dropped
        else -> throw BadBytes("Came $variant")
    }

    private fun pairOfTextAndText(from: FlatPairOfTextAndText) = Pair(from.first(), from.second())
}
