// Made by rust/phone-mirror from alfonso-rules/crates/mail-page/src/private.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.mailrules

/**
 * An address, a name or words that somebody has typed. Its `Debug` says only how long it is, so everything that holds
 * one can be logged.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class Private(val text: String) {
    override fun toString() = "Private(..)"
}
