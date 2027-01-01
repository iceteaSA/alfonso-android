// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.Arrived
import io.cortexkit.alfonso.bridge.Came
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.Opening
import io.cortexkit.alfonso.bridge.flat.Arrived as FlatArrived
import io.cortexkit.alfonso.bridge.flat.Came as FlatCame
import io.cortexkit.alfonso.bridge.flat.CameVariant as FlatCameVariant
import io.cortexkit.alfonso.bridge.flat.OnFeature as FlatOnFeature
import io.cortexkit.alfonso.bridge.flat.OnFeatureVariant as FlatOnFeatureVariant
import io.cortexkit.alfonso.bridge.flat.Opening as FlatOpening
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndText as FlatPairOfTextAndText

/** Each function puts one value into the buffer and returns its place there. */
internal class BytesWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun opening(from: Opening): Int {
        val config = all.core.config(from.config)
        val alertsFolder = text(from.alertsFolder)
        val world = from.world?.let { text(it) } ?: 0
        FlatOpening.startOpening(to)
        FlatOpening.addConfig(to, config)
        FlatOpening.addAlertsFolder(to, alertsFolder)
        FlatOpening.addWorld(to, world)
        return FlatOpening.endOpening(to)
    }

    fun onFeature(from: OnFeature): Int = when (from) {
        is OnFeature.Open -> {
            val page = all.features.inFeaturesOpen(from.page)
            FlatOnFeature.startOnFeature(to)
            FlatOnFeature.addVariant(to, FlatOnFeatureVariant.Open)
            FlatOnFeature.addPage(to, page)
            FlatOnFeature.endOnFeature(to)
        }
        is OnFeature.Waits -> {
            val waits = all.views.waitsKey(from.waits)
            FlatOnFeature.startOnFeature(to)
            FlatOnFeature.addVariant(to, FlatOnFeatureVariant.Waits)
            FlatOnFeature.addWaits(to, waits)
            FlatOnFeature.endOnFeature(to)
        }
        is OnFeature.Input -> {
            val input = all.features.inFeaturesInput(from.input)
            FlatOnFeature.startOnFeature(to)
            FlatOnFeature.addVariant(to, FlatOnFeatureVariant.Input)
            FlatOnFeature.addInputPage(to, from.page)
            FlatOnFeature.addInput(to, input)
            FlatOnFeature.endOnFeature(to)
        }
        is OnFeature.Close -> {
            FlatOnFeature.startOnFeature(to)
            FlatOnFeature.addVariant(to, FlatOnFeatureVariant.Close)
            FlatOnFeature.addClosePage(to, from.page)
            FlatOnFeature.endOnFeature(to)
        }
        is OnFeature.OnTop -> {
            FlatOnFeature.startOnFeature(to)
            FlatOnFeature.addVariant(to, FlatOnFeatureVariant.OnTop)
            from.page?.let { present { FlatOnFeature.addOnTopPage(to, it) } }
            FlatOnFeature.endOnFeature(to)
        }
        OnFeature.Restored -> {
            FlatOnFeature.startOnFeature(to)
            FlatOnFeature.addVariant(to, FlatOnFeatureVariant.Restored)
            FlatOnFeature.endOnFeature(to)
        }
    }

    fun arrived(from: Arrived): Int {
        val what = came(from.what)
        val onScreen = places(from.onScreen) { text(it) }
        val language = text(from.language)
        FlatArrived.startArrived(to)
        FlatArrived.addWhat(to, what)
        FlatArrived.addOnScreen(to, onScreen)
        FlatArrived.addLanguage(to, language)
        return FlatArrived.endArrived(to)
    }

    fun came(from: Came): Int = when (from) {
        is Came.Message -> {
            val fields = places(from.fields) { pairOfTextAndText(it) }
            FlatCame.startCame(to)
            FlatCame.addVariant(to, FlatCameVariant.Message)
            FlatCame.addFields(to, fields)
            FlatCame.endCame(to)
        }
        Came.Dropped -> {
            FlatCame.startCame(to)
            FlatCame.addVariant(to, FlatCameVariant.Dropped)
            FlatCame.endCame(to)
        }
    }

    private fun pairOfTextAndText(from: Pair<String, String>): Int {
        val first = text(from.first)
        val second = text(from.second)
        FlatPairOfTextAndText.startPairOfTextAndText(to)
        FlatPairOfTextAndText.addFirst(to, first)
        FlatPairOfTextAndText.addSecond(to, second)
        return FlatPairOfTextAndText.endPairOfTextAndText(to)
    }
}
