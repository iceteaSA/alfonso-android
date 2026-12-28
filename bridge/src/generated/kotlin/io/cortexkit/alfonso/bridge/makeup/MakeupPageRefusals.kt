// Made by rust/phone-mirror from rust/phone-makeup/src/page/refusals.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.makeup

/** Where on the page a refusal stands. */
sealed interface RefusedAt {
    /** At the bottom, as [Said.Refused]. */
    data object Bar : RefusedAt

    /** On this row: [Key.Flow], [Key.Plugin] or [Key.Ability]. */
    data class Row(val key: Key) : RefusedAt
}
