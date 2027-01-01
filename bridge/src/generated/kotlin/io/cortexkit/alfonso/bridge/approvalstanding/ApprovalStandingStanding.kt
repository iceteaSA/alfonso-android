// Made by rust/phone-mirror from alfonso-rules/crates/approval-standing/src/standing.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approvalstanding

/**
 * What a page of changed settings or of "Verify it's you" has to say about this phone. There are no other notes, and
 * for every other `Standing` the page stays as it is.
 */
enum class Note {
    /** The person still has to say yes to this phone on the computer. */
    Waits,

    /** No answer from this phone counts there. */
    NotListed,
}
