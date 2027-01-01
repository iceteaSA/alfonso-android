// Made by rust/phone-mirror from rust/phone-all/src/computer_devices/view.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.sentences.Sentence

/** Whether the Devices section may use its current reading. */
sealed interface DevicesStatus {
    /** There is no current reading, though a previous reading may still be shown. */
    data class Waiting(val devicesBlocked: DevicesBlocked) : DevicesStatus

    /** This computer does not offer a Devices section. */
    data object Unsupported : DevicesStatus

    /** The displayed reading is current. */
    data object Current : DevicesStatus
}

/** Why an action or a reading is currently unavailable. */
sealed interface DevicesBlocked {
    /** There is no answering connection. */
    data object Offline : DevicesBlocked

    /** The active connection doesn't have the required proof. */
    data object NoPhoneProof : DevicesBlocked

    /** The authenticated identity or pairing doesn't match. */
    data object Identity : DevicesBlocked

    /** There isn't a current reading. */
    data object NoReading : DevicesBlocked

    /** The required operation isn't offered. */
    data object MissingOperation : DevicesBlocked

    /** What the service offered for this action. */
    data class Offer(val devicesOffer: DevicesOffer) : DevicesBlocked

    /** There is no current interactive approval key. */
    data object NoApprovalKey : DevicesBlocked

    /** Another change is in progress. */
    data object Busy : DevicesBlocked

    /** An unchecked request was refused and a new reading must offer a check. */
    data object RefreshNeedsCheck : DevicesBlocked

    /** The result of an earlier request is unknown. */
    data object Unsettled : DevicesBlocked
}

/** The service's typed offer or refusal to offer an action. */
enum class DevicesOffer {
    /** Offered without local signing. */
    Yes,

    /** Offered with interactive signing. */
    Check,

    /** This phone cannot unpair itself here. */
    ThisPhone,

    /** The computer isn't signed in. */
    NotSignedIn,

    /** The computer cannot do it now. */
    Unavailable,

    /** The service didn't give a recognized offer. */
    Unknown,
}

/** The displayed Devices section, including the account name if read. */
data class DevicesSection(
    /** The section heading. */
    val title: Sentence,
    /** The account name, once the computer has answered. */
    val rename: DevicesRename?,
    /** The device rows, in the service's order. */
    val rows: List<DevicesRow>,
    /** The missing computer pairings. */
    val links: List<DevicesLink>,
    /** Explanations that apply to the whole section. */
    val lines: List<Sentence>,
)

/** The account name and its editor's words. The name is never a phone-local nickname. */
data class DevicesRename(
    /** The label beside the account name. */
    val label: Sentence,
    /** Marks the computer whose page is open when it is the main computer. */
    val main: Sentence?,
    /** The account name as read from the computer; also the initial edit value. */
    val name: String?,
    /** The placeholder for an absent name. */
    val noName: Sentence,
    /** Opens the name editor. */
    val button: DevicesButton?,
    /** An explanation particular to renaming. */
    val why: Sentence?,
    /** Why the control cannot be pressed. */
    val blocked: DevicesBlocked?,
    /** The editor's heading. */
    val ask: Sentence,
    /** The explanation in the editor. */
    val text: Sentence,
    /** The label to save the edit. */
    val save: Sentence,
    /** The label to abandon the edit. */
    val cancel: Sentence,
)

/** A rendered device and its optional unpair control. */
data class DevicesRow(
    /** The row's stable device fingerprint, not its action handle. */
    val fingerprint: String,
    /** Whether another device shares the name. */
    val duplicateName: Boolean,
    /** The picture that goes with the row. */
    val icon: DevicesIcon,
    /** The device's displayed name, including any disambiguating mark. */
    val name: Sentence,
    /** The row's badges and presence or age. */
    val details: List<Sentence>,
    /** Opens the unpairing question. */
    val button: DevicesButton?,
    /** An explanation particular to this row. */
    val why: Sentence?,
    /** Why the control cannot be pressed. */
    val blocked: DevicesBlocked?,
)

/** The kind of picture beside a device. */
enum class DevicesIcon {
    /** A computer. */
    Computer,

    /** A phone, tablet, or simulator. */
    Phone,

    /** An unrecognized kind. */
    Unknown,
}

/** Two computers the connected computer can offer to pair. */
data class DevicesLink(
    /** The first computer's fingerprint, in the service's order. */
    val left: String,
    /** The second computer's fingerprint. */
    val right: String,
    /** Describes the computers that could be paired. */
    val text: Sentence,
    /** Asks the computer to start pairing them. */
    val button: DevicesButton?,
    /** An explanation particular to this link. */
    val why: Sentence?,
    /** Why the control cannot be pressed. */
    val blocked: DevicesBlocked?,
)

/** A button is disabled if it has no handle. */
data class DevicesButton(
    /** What the button says. */
    val label: Sentence,
    /** What to return for this exact button, if enabled. */
    val handle: Long?,
)

/** The displayed identity of an action's original computer or device. */
data class DevicesPeer(
    /** The displayed device's verified pairing fingerprint. */
    val fingerprint: String,
    /** The name from the computer, if supplied. */
    val name: String?,
    /** Whether another displayed peer shares the name. */
    val duplicateName: Boolean,
)

/** What the person is being asked to confirm before unpairing a device. */
data class DevicesConfirmation(
    /** What to return in the answer to this question. */
    val handle: Long,
    /** The computer whose pairing would be removed. */
    val computer: DevicesPeer,
    /** The device that would be unpaired. */
    val target: DevicesPeer,
    /** Whether unpairing is offered only with an interactive approval check. */
    val check: Boolean,
    /** The question's title. */
    val title: Sentence,
    /** The paragraphs under the title. */
    val texts: List<Sentence>,
    /** The label for accepting. */
    val yes: Sentence,
    /** The label for declining. */
    val no: Sentence,
)

/** What came of the original action, not what a later page reading happened to show. */
data class DevicesOutcome(
    /** The computer as displayed when the person acted. */
    val computer: DevicesPeer,
    /** The action as requested, with its original targets. */
    val action: DevicesAction,
    /** The validated proposed name for a rename, whether or not it took effect. */
    val name: String?,
    /** What is known about the result. */
    val result: DevicesResult,
    /** The explanation to show, if any. */
    val text: Sentence?,
)

/** The original action and its displayed targets, if any. */
sealed interface DevicesAction {
    /** Save a new account name on this computer. */
    data object Rename : DevicesAction

    /** Remove a device's pairing with this computer. */
    data class Unpair(
        /** The device selected for removal. */
        val target: DevicesPeer,
        /** Whether the offer required an interactive approval check. */
        val check: Boolean,
    ) : DevicesAction

    /** Pair two computers. */
    data class Introduce(
        /** The first computer in the offer. */
        val left: DevicesPeer,
        /** The second computer in the offer. */
        val right: DevicesPeer,
    ) : DevicesAction
}

/** The typed result, including where nobody can say if an issued request took effect. */
sealed interface DevicesResult {
    /** The service confirmed completion. */
    data object Confirmed : DevicesResult

    /** The person took the action back. */
    data object Cancelled : DevicesResult

    /** The phone did not issue the request. */
    data class NotSent(val devicesNotSent: DevicesNotSent) : DevicesResult

    /** The service explicitly refused it. */
    data class Refused(val devicesRefusal: DevicesRefusal) : DevicesResult

    /** There is no reliable answer about the issued request. */
    data object Unknown : DevicesResult
}

/** Why a mutation did not go out. */
enum class DevicesNotSent {
    /** The binding changed before the request went out. */
    Superseded,

    /** The name does not meet the service's rules. */
    InvalidName,

    /** There was no current time sample or approval expired. */
    Clock,

    /** The signature did not match the current key and statement. */
    Signature,

    /** The interactive key was unable to sign. */
    SigningFailed,

    /** The phone established that the request did not go out. */
    Transport,

    /** The result of an earlier identical change is unknown. */
    Unsettled,
}

/** A typed service refusal, with no arbitrary service text. */
enum class DevicesRefusal {
    /** The service requires an approval. */
    ApprovalRequired,

    /** The service rejected the supplied approval. */
    InvalidApproval,

    /** The service cannot do it now. */
    Unavailable,

    /** The service did not expose the operation. */
    NotExposed,

    /** The service rejected the request format. */
    BadRequest,

    /** The pairing did not match. */
    PairingChanged,
}
