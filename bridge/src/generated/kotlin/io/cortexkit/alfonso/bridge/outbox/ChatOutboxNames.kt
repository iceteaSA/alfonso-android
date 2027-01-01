// Made by rust/phone-mirror from alfonso-rules/crates/chat-outbox/src/names.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.outbox

/**
 * A message or a post. It's the id of the person's command, the key of the record and the id under which the computer
 * recognizes a repeat, all in one.
 *
 * The services take 1 to 64 letters, digits, `-` and `_`. A new UUID for each message fits.
 */
@JvmInline
value class MessageId(val text: String)

/** A file that goes with a message, as the app has named it. It stays the same when a photo is made smaller. */
@JvmInline
value class FileId(val text: String)
