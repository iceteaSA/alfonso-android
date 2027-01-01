// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InPanelOnPanel as FlatInPanelOnPanel
import io.cortexkit.alfonso.bridge.flat.InPanelOnPanelVariant as FlatInPanelOnPanelVariant
import io.cortexkit.alfonso.bridge.flat.InPanelSpeed as FlatInPanelSpeed
import io.cortexkit.alfonso.bridge.flat.InPanelSpeedVariant as FlatInPanelSpeedVariant
import io.cortexkit.alfonso.bridge.panel.OnPanel as OnPanelOfPanel
import io.cortexkit.alfonso.bridge.panel.Speed as SpeedOfPanel

/** Each function puts one value into the buffer and returns its place there. */
internal class PanelWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inPanelSpeed(from: SpeedOfPanel): Int = when (from) {
        SpeedOfPanel.Standard -> {
            FlatInPanelSpeed.startInPanelSpeed(to)
            FlatInPanelSpeed.addVariant(to, FlatInPanelSpeedVariant.Standard)
            FlatInPanelSpeed.endInPanelSpeed(to)
        }
        SpeedOfPanel.Fast -> {
            FlatInPanelSpeed.startInPanelSpeed(to)
            FlatInPanelSpeed.addVariant(to, FlatInPanelSpeedVariant.Fast)
            FlatInPanelSpeed.endInPanelSpeed(to)
        }
        SpeedOfPanel.Ultrafast -> {
            FlatInPanelSpeed.startInPanelSpeed(to)
            FlatInPanelSpeed.addVariant(to, FlatInPanelSpeedVariant.Ultrafast)
            FlatInPanelSpeed.endInPanelSpeed(to)
        }
        is SpeedOfPanel.Other -> {
            val word = text(from.word)
            val name = text(from.name)
            FlatInPanelSpeed.startInPanelSpeed(to)
            FlatInPanelSpeed.addVariant(to, FlatInPanelSpeedVariant.Other)
            FlatInPanelSpeed.addWord(to, word)
            FlatInPanelSpeed.addName(to, name)
            FlatInPanelSpeed.endInPanelSpeed(to)
        }
    }

    fun inPanelOnPanel(from: OnPanelOfPanel): Int = when (from) {
        OnPanelOfPanel.OpensList -> {
            FlatInPanelOnPanel.startInPanelOnPanel(to)
            FlatInPanelOnPanel.addVariant(to, FlatInPanelOnPanelVariant.OpensList)
            FlatInPanelOnPanel.endInPanelOnPanel(to)
        }
        OnPanelOfPanel.ClosesList -> {
            FlatInPanelOnPanel.startInPanelOnPanel(to)
            FlatInPanelOnPanel.addVariant(to, FlatInPanelOnPanelVariant.ClosesList)
            FlatInPanelOnPanel.endInPanelOnPanel(to)
        }
        is OnPanelOfPanel.Searches -> {
            val text = text(from.text)
            FlatInPanelOnPanel.startInPanelOnPanel(to)
            FlatInPanelOnPanel.addVariant(to, FlatInPanelOnPanelVariant.Searches)
            FlatInPanelOnPanel.addText(to, text)
            FlatInPanelOnPanel.endInPanelOnPanel(to)
        }
        is OnPanelOfPanel.TapsRow -> {
            val provider = text(from.provider)
            val model = text(from.model)
            FlatInPanelOnPanel.startInPanelOnPanel(to)
            FlatInPanelOnPanel.addVariant(to, FlatInPanelOnPanelVariant.TapsRow)
            FlatInPanelOnPanel.addProvider(to, provider)
            FlatInPanelOnPanel.addModel(to, model)
            FlatInPanelOnPanel.endInPanelOnPanel(to)
        }
        is OnPanelOfPanel.TapsEffort -> {
            val provider = text(from.provider)
            val model = text(from.model)
            val effort = text(from.effort)
            FlatInPanelOnPanel.startInPanelOnPanel(to)
            FlatInPanelOnPanel.addVariant(to, FlatInPanelOnPanelVariant.TapsEffort)
            FlatInPanelOnPanel.addProvider(to, provider)
            FlatInPanelOnPanel.addModel(to, model)
            FlatInPanelOnPanel.addEffort(to, effort)
            FlatInPanelOnPanel.endInPanelOnPanel(to)
        }
        is OnPanelOfPanel.TapsSpeed -> {
            val provider = text(from.provider)
            val model = text(from.model)
            val speed = inPanelSpeed(from.speed)
            FlatInPanelOnPanel.startInPanelOnPanel(to)
            FlatInPanelOnPanel.addVariant(to, FlatInPanelOnPanelVariant.TapsSpeed)
            FlatInPanelOnPanel.addProvider(to, provider)
            FlatInPanelOnPanel.addModel(to, model)
            FlatInPanelOnPanel.addSpeed(to, speed)
            FlatInPanelOnPanel.endInPanelOnPanel(to)
        }
        OnPanelOfPanel.TriesAgain -> {
            FlatInPanelOnPanel.startInPanelOnPanel(to)
            FlatInPanelOnPanel.addVariant(to, FlatInPanelOnPanelVariant.TriesAgain)
            FlatInPanelOnPanel.endInPanelOnPanel(to)
        }
        is OnPanelOfPanel.OpensChange -> {
            FlatInPanelOnPanel.startInPanelOnPanel(to)
            FlatInPanelOnPanel.addVariant(to, FlatInPanelOnPanelVariant.OpensChange)
            FlatInPanelOnPanel.addSeen(to, from.seen.number)
            FlatInPanelOnPanel.endInPanelOnPanel(to)
        }
        is OnPanelOfPanel.KeepsModel -> {
            FlatInPanelOnPanel.startInPanelOnPanel(to)
            FlatInPanelOnPanel.addVariant(to, FlatInPanelOnPanelVariant.KeepsModel)
            FlatInPanelOnPanel.addSeen(to, from.seen.number)
            FlatInPanelOnPanel.endInPanelOnPanel(to)
        }
        is OnPanelOfPanel.PressesChange -> {
            val button = text(from.button)
            FlatInPanelOnPanel.startInPanelOnPanel(to)
            FlatInPanelOnPanel.addVariant(to, FlatInPanelOnPanelVariant.PressesChange)
            FlatInPanelOnPanel.addSeen(to, from.seen.number)
            FlatInPanelOnPanel.addButton(to, button)
            FlatInPanelOnPanel.endInPanelOnPanel(to)
        }
        OnPanelOfPanel.ClosesChange -> {
            FlatInPanelOnPanel.startInPanelOnPanel(to)
            FlatInPanelOnPanel.addVariant(to, FlatInPanelOnPanelVariant.ClosesChange)
            FlatInPanelOnPanel.endInPanelOnPanel(to)
        }
    }
}
