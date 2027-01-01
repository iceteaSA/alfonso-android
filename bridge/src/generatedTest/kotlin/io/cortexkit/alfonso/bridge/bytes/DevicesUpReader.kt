// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.devices.Button as ButtonOfDevices
import io.cortexkit.alfonso.bridge.devices.CardId as CardIdOfDevices
import io.cortexkit.alfonso.bridge.devices.DisplayedActions as DisplayedActionsOfDevices
import io.cortexkit.alfonso.bridge.devices.Kind as KindOfDevices
import io.cortexkit.alfonso.bridge.devices.Sheet as SheetOfDevices
import io.cortexkit.alfonso.bridge.devices.Tap as TapOfDevices
import io.cortexkit.alfonso.bridge.devices.Version as VersionOfDevices
import io.cortexkit.alfonso.bridge.flat.InDevicesCardId as FlatInDevicesCardId
import io.cortexkit.alfonso.bridge.flat.InDevicesDisplayedActions as FlatInDevicesDisplayedActions
import io.cortexkit.alfonso.bridge.flat.InDevicesSheet as FlatInDevicesSheet
import io.cortexkit.alfonso.bridge.flat.InDevicesTap as FlatInDevicesTap

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class DevicesUpReader(private val all: UpReader) {
    private val inDevicesDisplayedActionsSheet = FlatInDevicesSheet()

    fun inDevicesDisplayedActions(from: FlatInDevicesDisplayedActions): DisplayedActionsOfDevices = DisplayedActionsOfDevices(
        sheet = inDevicesSheet(from.sheet(inDevicesDisplayedActionsSheet)),
        revision = from.revision(),
    )

    fun inDevicesSheet(from: FlatInDevicesSheet): SheetOfDevices = SheetOfDevices(
        account = from.account(),
        id = from.id(),
    )

    fun inDevicesCardId(from: FlatInDevicesCardId): CardIdOfDevices = CardIdOfDevices(
        kind = inDevicesKind(from.kind()),
        id = from.id(),
    )

    fun inDevicesKind(number: Int): KindOfDevices = KindOfDevices.entries[number]

    fun inDevicesTap(from: FlatInDevicesTap): TapOfDevices = TapOfDevices(
        version = VersionOfDevices(from.version()),
        button = inDevicesButton(from.button()),
    )

    fun inDevicesButton(number: Int): ButtonOfDevices = ButtonOfDevices.entries[number]
}
