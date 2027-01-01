// Made by rust/phone-mirror from alfonso-rules/crates/phone-merge/src/waiting.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** How many questions and approvals wait for the person at one Fonso, from all computers together. */
data class Badge(
    /**
     * All that wait, also what its workers ask and what this version of the app can't read, but not what the person has
     * kept for later or what has ended.
     */
    val waiting: Long,
    /** Those among them that the Fonso stands still for. */
    val stopping: Long,
    /**
     * `false` while its computer hasn't been read. Then there are at least as many, and 0 means "can't tell", never
     * "none".
     */
    val exact: Boolean,
)
