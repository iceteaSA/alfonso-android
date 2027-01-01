// Made by rust/phone-mirror from rust/phone-all/src/computer_devices.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.approvalwords.AskAgainWords

/** Open Devices alongside this computer's page. */
data class OpenComputerDevices(
    /** Whose computer page is open. */
    val computer: ComputerKey,
)

/** A choice on the current Devices section. The handles are local to the feature, not service ids. */
sealed interface OnComputerDevices {
    /** Save a new account name with the visible Rename button's handle. */
    data class Save(
        /** The Rename button as shown when editing started. */
        val handle: Long,
        /** The edited account name. */
        val name: String,
    ) : OnComputerDevices

    /** Ask about unpairing the device whose button was pressed. */
    data class Unpair(
        /** The visible device's Unpair button. */
        val handle: Long,
    ) : OnComputerDevices

    /** Accept the displayed unpairing question. */
    data class Confirm(
        /** The question being accepted, not the button that opened it. */
        val handle: Long,
    ) : OnComputerDevices

    /** Dismiss the displayed unpairing question. */
    data class Cancel(
        /** The question being dismissed. */
        val handle: Long,
    ) : OnComputerDevices

    /** Ask the computer to pair the displayed computers. */
    data class PairThem(
        /** The button for the missing link as shown. */
        val handle: Long,
    ) : OnComputerDevices

    /** Read the page again without sending a change. */
    data object Refresh : OnComputerDevices

    /** The computer page moved to or from the front of the screen. */
    data class Visible(
        /** Whether this computer's page is the one the person is looking at. */
        val visible: Boolean,
    ) : OnComputerDevices

    /** Ask this computer to accept approvals from this phone again. */
    data object AskAgain : OnComputerDevices
}

/** The Devices section on the paired computer's page. */
data class ComputerDevicesPage(
    /** The local computer whose page is open. */
    val computer: ComputerKey,
    /** Whether a current reading is available. */
    val status: DevicesStatus,
    /** The translated section, absent for a computer without the read operation. */
    val section: DevicesSection?,
    /** The approval-key card, independent of whether the computer has a list of devices. */
    val approvalKey: ApprovalKeyCard?,
    /** Whether a change is pending or the person is being asked to confirm or sign one. */
    val busy: Boolean,
    /** The exact unpairing question, if still current. */
    val confirmation: DevicesConfirmation?,
    /** What came of the last action, if any. */
    val outcome: DevicesOutcome?,
)

/** What the computer's page says about approvals from this phone. */
data class ApprovalKeyCard(
    /** Whether a tap can start a registration. */
    val canPress: Boolean,
    /** A registration or its confirmation read is under way. */
    val isUnderWay: Boolean,
    /** The card's note, button and last outcome. */
    val words: AskAgainWords,
)
