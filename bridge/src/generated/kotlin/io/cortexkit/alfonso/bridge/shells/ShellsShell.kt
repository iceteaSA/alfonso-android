// Made by rust/phone-mirror from rust/phone-shells/src/shell.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.shells

/** How a command has ended. */
data class End(
    /** The code that it gave, when there is one. */
    val code: Long?,
    /** The signal that ended it. */
    val signal: Long?,
    /**
     * Why, in the word of Agent Foundational Toolkit: `exited`, `timed_out`, `killed`, `cancelled`, `lost`, or one that
     * is new.
     */
    val why: String?,
    /** When, in milliseconds since 1970. */
    val at: Long?,
)
