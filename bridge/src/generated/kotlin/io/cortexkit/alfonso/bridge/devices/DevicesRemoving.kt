// Made by rust/phone-mirror from rust/phone-devices/src/removing.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.devices

/** A row to draw in the shared Other connections card. It does not say what runs on the computer. */
data class OtherConnection(
    /** The display-safe account name, if it has anything to read. */
    val name: String?,
    /** The desktop platform reported by the registry. */
    val platform: System,
    /** Unix milliseconds of last contact with the service. */
    val lastSeenMs: Long,
    /** The short or full display mark for a repeated or missing name, never a lookup key. */
    val keyMark: String?,
    /** An opaque row action. It is not a request, proof or authorization. */
    val handle: Long,
)

/**
 * The shared page, with drawing facts for its Other connections card if present.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class RemovalPage(
    /** The shared words and controls in their draw order. */
    val page: io.cortexkit.alfonso.bridge.removecomputer.Page,
    /** Rows for `Card::Others`, in roster order. */
    val others: List<OtherConnection>,
) {
    override fun toString() = "RemovalPage(..)"
}
