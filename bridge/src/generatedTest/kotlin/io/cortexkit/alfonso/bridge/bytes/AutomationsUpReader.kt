// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.automations.Action as ActionOfAutomations
import io.cortexkit.alfonso.bridge.automations.AutomationKey as AutomationKeyOfAutomations
import io.cortexkit.alfonso.bridge.automations.Filter as FilterOfAutomations
import io.cortexkit.alfonso.bridge.automations.View as ViewOfAutomations
import io.cortexkit.alfonso.bridge.flat.InAutomationsAutomationKey as FlatInAutomationsAutomationKey
import io.cortexkit.alfonso.bridge.flat.InAutomationsFilter as FlatInAutomationsFilter
import io.cortexkit.alfonso.bridge.flat.InAutomationsView as FlatInAutomationsView
import io.cortexkit.alfonso.bridge.flat.InAutomationsViewVariant as FlatInAutomationsViewVariant

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class AutomationsUpReader(private val all: UpReader) {
    private val inAutomationsViewAllFilter = FlatInAutomationsFilter()
    private val inAutomationsViewKindFilter = FlatInAutomationsFilter()
    private val inAutomationsViewPausedFilter = FlatInAutomationsFilter()

    fun inAutomationsView(from: FlatInAutomationsView): ViewOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsViewVariant.All -> ViewOfAutomations.All(
            search = from.search(),
            filter = inAutomationsFilter(from.filter(inAutomationsViewAllFilter)),
        )
        FlatInAutomationsViewVariant.Kind -> ViewOfAutomations.Kind(
            id = from.id(),
            filter = inAutomationsFilter(from.filter(inAutomationsViewKindFilter)),
        )
        FlatInAutomationsViewVariant.Paused -> ViewOfAutomations.Paused(
            filter = inAutomationsFilter(from.filter(inAutomationsViewPausedFilter)),
        )
        FlatInAutomationsViewVariant.Templates -> ViewOfAutomations.Templates(search = from.search())
        FlatInAutomationsViewVariant.Template -> ViewOfAutomations.Template(text = from.text())
        FlatInAutomationsViewVariant.Removed -> ViewOfAutomations.Removed
        else -> throw BadBytes("ViewOfAutomations $variant")
    }

    fun inAutomationsFilter(from: FlatInAutomationsFilter): FilterOfAutomations = FilterOfAutomations(
        fonsos = list(from.fonsosLength()) { FonsoId(from.fonsos(it)) },
        workspaces = list(from.workspacesLength()) { from.workspaces(it) },
    )

    fun inAutomationsAutomationKey(from: FlatInAutomationsAutomationKey): AutomationKeyOfAutomations = AutomationKeyOfAutomations(
        computer = ComputerKey(from.computer()),
        id = from.id(),
    )

    fun inAutomationsAction(number: Int): ActionOfAutomations = ActionOfAutomations.entries[number]
}
