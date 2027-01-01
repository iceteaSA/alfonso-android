// Made by rust/phone-mirror from alfonso-rules/crates/phone-signed/src/keys.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.signed

/**
 * The fingerprint under which a computer knows this phone since the pairing: 32 hex digits. It belongs to the
 * connection and has nothing to do with the `ApprovalKey`.
 */
@JvmInline
value class Pairing(val text: String)
