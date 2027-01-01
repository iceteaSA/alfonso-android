// Made by rust/phone-mirror from rust/phone-core/src/devices.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.devices.Approvals
import io.cortexkit.alfonso.bridge.devices.Arrival
import io.cortexkit.alfonso.bridge.devices.CardId
import io.cortexkit.alfonso.bridge.devices.Deletion
import io.cortexkit.alfonso.bridge.devices.Page
import io.cortexkit.alfonso.bridge.devices.Section

/**
 * The content of [View.Account]: everything about new devices, removals and the deletion of the account. Always whole.
 *
 * The 12 digits of a device that wants to join are nowhere in it. Whether what was typed is right is all that anybody
 * hears.
 */
data class AccountFacts(
    /** The section "Account" of the bell. Its rows stand above the approvals of the computers. */
    val section: Section,
    /** The page of one card, with the number that each [OnCard] on it gives back. `null` when none is open. */
    val card: Pair<Long, Page>?,
    /**
     * The deletion of the account that somebody has asked for, here or on another device: for its row in the bell, for
     * its own page, and for the pages of a phone without a computer. It's there as long as it waits. After its end it
     * says how it has ended until the person goes to another page than this one and the bell. "Cancel deletion" is
     * [OnAccount.CancelDeletion].
     */
    val deletion: Deletion?,
    /**
     * The page on which the person asks for the deletion themselves. `null` when it isn't open. Its inputs are
     * [OnAccount.Delete].
     */
    val asking: io.cortexkit.alfonso.bridge.deletion.Page?,
    /**
     * The row "Delete account" stands in the settings. **Not in this version of the app,** and never while a deletion
     * waits.
     */
    val offersDeletion: Boolean,
    /** What is shown after a tapped alert, until there's a place to go to. That comes as [Given.Show]. */
    val arrival: Arrival?,
    /** How this phone stands with its approval key, for the settings. */
    val approvals: Approvals,
    /** The oldest new-device request not yet opened on setup on this visit. */
    val setupRequest: SetupRequest?,
    /** Which return to setup the request is for; `null` on the first visit. */
    val setupVisit: Long?,
)

/** A request that can open over setup. The handle is only valid for this offer from the core. */
data class SetupRequest(
    /** The request whose page will be shown. */
    val card: CardId,
    /** The handle identifies this offer, so a command from an earlier account can't open it. */
    val handle: Long,
)
