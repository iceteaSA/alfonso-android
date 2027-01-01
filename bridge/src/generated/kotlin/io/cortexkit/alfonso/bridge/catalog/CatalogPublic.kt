// Made by rust/phone-mirror from alfonso-rules/crates/phone-catalog/src/public.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.catalog

/** What a memory pack is for. */
data class Memory(
    /** Whose memory it is: `project`, `agent`, `base`, or a word of a later version. */
    val role: String?,
    /**
     * The kinds of projects that it serves, by their names. `null` if that isn't said, which is another thing than
     * none.
     */
    val serves: kotlin.collections.List<String>?,
    /** The kinds of projects that take it by themselves. */
    val defaultFor: kotlin.collections.List<String>?,
    /** What this installed version says about itself. Only a computer sends it. */
    val summary: String?,
)
