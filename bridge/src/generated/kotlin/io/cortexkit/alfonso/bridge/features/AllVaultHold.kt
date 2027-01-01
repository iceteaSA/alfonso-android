// Made by rust/phone-mirror from rust/phone-all/src/vault_hold.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.approvalwords.VaultHoldWords

/** How to allow this phone to use a paired computer's vault. */
data class VaultHold(
    /** Which computer to ask again after following the instructions. */
    val computer: ComputerKey,
    /** What to do on that computer. */
    val words: VaultHoldWords,
)
