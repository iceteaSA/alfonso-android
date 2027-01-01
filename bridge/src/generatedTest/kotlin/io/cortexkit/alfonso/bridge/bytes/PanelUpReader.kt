// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InPanelOnPanel as FlatInPanelOnPanel
import io.cortexkit.alfonso.bridge.flat.InPanelOnPanelVariant as FlatInPanelOnPanelVariant
import io.cortexkit.alfonso.bridge.flat.InPanelSpeed as FlatInPanelSpeed
import io.cortexkit.alfonso.bridge.flat.InPanelSpeedVariant as FlatInPanelSpeedVariant
import io.cortexkit.alfonso.bridge.panel.DecisionId as DecisionIdOfPanel
import io.cortexkit.alfonso.bridge.panel.OnPanel as OnPanelOfPanel
import io.cortexkit.alfonso.bridge.panel.Speed as SpeedOfPanel

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class PanelUpReader(private val all: UpReader) {
    private val inPanelOnPanelTapsSpeedSpeed = FlatInPanelSpeed()

    fun inPanelSpeed(from: FlatInPanelSpeed): SpeedOfPanel = when (val variant = from.variant()) {
        FlatInPanelSpeedVariant.Standard -> SpeedOfPanel.Standard
        FlatInPanelSpeedVariant.Fast -> SpeedOfPanel.Fast
        FlatInPanelSpeedVariant.Ultrafast -> SpeedOfPanel.Ultrafast
        FlatInPanelSpeedVariant.Other -> SpeedOfPanel.Other(word = from.word(), name = from.name())
        else -> throw BadBytes("SpeedOfPanel $variant")
    }

    fun inPanelOnPanel(from: FlatInPanelOnPanel): OnPanelOfPanel = when (val variant = from.variant()) {
        FlatInPanelOnPanelVariant.OpensList -> OnPanelOfPanel.OpensList
        FlatInPanelOnPanelVariant.ClosesList -> OnPanelOfPanel.ClosesList
        FlatInPanelOnPanelVariant.Searches -> OnPanelOfPanel.Searches(text = from.text())
        FlatInPanelOnPanelVariant.TapsRow -> OnPanelOfPanel.TapsRow(provider = from.provider(), model = from.model())
        FlatInPanelOnPanelVariant.TapsEffort -> OnPanelOfPanel.TapsEffort(
            provider = from.provider(),
            model = from.model(),
            effort = from.effort(),
        )
        FlatInPanelOnPanelVariant.TapsSpeed -> OnPanelOfPanel.TapsSpeed(
            provider = from.provider(),
            model = from.model(),
            speed = inPanelSpeed(from.speed(inPanelOnPanelTapsSpeedSpeed)),
        )
        FlatInPanelOnPanelVariant.TriesAgain -> OnPanelOfPanel.TriesAgain
        FlatInPanelOnPanelVariant.OpensChange -> OnPanelOfPanel.OpensChange(seen = DecisionIdOfPanel(from.seen()))
        FlatInPanelOnPanelVariant.KeepsModel -> OnPanelOfPanel.KeepsModel(seen = DecisionIdOfPanel(from.seen()))
        FlatInPanelOnPanelVariant.PressesChange -> OnPanelOfPanel.PressesChange(seen = DecisionIdOfPanel(from.seen()), button = from.button())
        FlatInPanelOnPanelVariant.ClosesChange -> OnPanelOfPanel.ClosesChange
        else -> throw BadBytes("OnPanelOfPanel $variant")
    }
}
