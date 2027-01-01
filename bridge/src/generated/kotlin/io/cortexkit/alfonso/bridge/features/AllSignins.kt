// Made by rust/phone-mirror from rust/phone-all/src/signins.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.CauseOn
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.connections.ConnectionKey
import io.cortexkit.alfonso.bridge.signins.AccessPage
import io.cortexkit.alfonso.bridge.signins.Action
import io.cortexkit.alfonso.bridge.signins.Cost
import io.cortexkit.alfonso.bridge.signins.Place
import io.cortexkit.alfonso.bridge.signins.Row
import io.cortexkit.alfonso.bridge.signins.Seen
import io.cortexkit.alfonso.bridge.signins.Sheet
import io.cortexkit.alfonso.bridge.signins.SheetId
import io.cortexkit.alfonso.bridge.signins.SignInPage

/** Where the person is. Each one but the list lies over those before it. */
sealed interface SignInsAt {
    /** At the list of all sign-ins and keys. */
    data object List : SignInsAt

    /**
     * At the computers of the row on which this one stands. A change belongs to one of them, so they choose one first.
     */
    data class Computers(val place: Place) : SignInsAt

    /** At this one, on its computer. */
    data class One(val place: Place) : SignInsAt

    /** At this permission to use it. */
    data class Access(val place: Place, val grant: String) : SignInsAt

    /** Find a credential from a spending row, then show its ordinary page or the list. */
    data class Credential(
        /** The computer whose spending status named it. */
        val computer: ComputerKey,
        /** The credential's id in a vault. */
        val id: String,
    ) : SignInsAt

    /** Open the list at the entries from this provider. */
    data class Provider(
        /** The provider named by the cause. */
        val provider: String,
        /** The computer whose cause named the provider, if known. */
        val computer: ComputerKey?,
    ) : SignInsAt
}

/** What the person does on the page. */
sealed interface OnSignIns {
    /** They pull the list down to read everything anew. */
    data object Read : OnSignIns

    /** They have tried to allow vault use and want this computer to be asked again. */
    data class RetryVault(val computer: ComputerKey) : OnSignIns

    /** They want only the rows with these words. An empty text brings all of them back. */
    data class Search(val text: String) : OnSignIns

    /** They go to another place of the page, or back. */
    data class Goes(val signInsAt: SignInsAt) : OnSignIns

    /** They tap on something that needs no choice, on the row that was on the screen. */
    data class Does(val seen: Seen, val action: Action) : OnSignIns

    /** They want to choose another plan. */
    data class OpenPlans(val seen: Seen) : OnSignIns

    /** They want to say how it's paid. */
    data class OpenCost(val seen: Seen) : OnSignIns

    /** They want to choose one of several versions. */
    data class OpenVersions(val seen: Seen) : OnSignIns

    /** They close the sheet without a choice. */
    data object CloseSheet : OnSignIns

    /** They choose this plan, or let the vault find it. */
    data class ChoosePlan(val sheet: SheetId, val plan: String?) : OnSignIns

    /** They choose how it's paid. */
    data class ChooseCost(val sheet: SheetId, val cost: Cost) : OnSignIns

    /** They choose the version to keep. */
    data class ChooseVersion(val sheet: SheetId, val version: String) : OnSignIns

    /** They open one of the linked services, as it was shown. */
    data class OpenService(
        /** The computer and the connection on it. */
        val key: ConnectionKey,
        /** The identity check that the destination will use. */
        val seen: io.cortexkit.alfonso.bridge.connections.Seen,
    ) : OnSignIns
}

/** All that the page shows. */
data class SignInsPage(
    /** Where the person is. */
    val at: SignInsAt,
    /** The words that the list was searched for. */
    val search: String,
    /** The list, with only those rows. */
    val list: io.cortexkit.alfonso.bridge.signins.Page,
    /** The paired computers that keep their vaults from this phone, instead of their unavailable notes. */
    val vaultHolds: List<VaultHold>,
    /** The row to bring into sight on a list opened from a cause. It does not open a sheet. */
    val focus: Place?,
    /** Everywhere but at the list: the row with all its computers. `null` when it isn't there any more. */
    val row: Row?,
    /** The page of one of them on its computer. It's there also below that of a permission. */
    val one: SignInPage?,
    /** The page of a permission. */
    val access: AccessPage?,
    /** The sheet over it. */
    val sheet: Sheet?,
    /** The services that use this sign-in, across its copies. Only on the sign-in detail. */
    val linkedServices: LinkedServices?,
    /**
     * More about the notes of the list that a computer is silent or that its vault couldn't be read, where the computer
     * has said why. By the same names.
     */
    val troubles: List<CauseOn>,
)
