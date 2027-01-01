// Made by rust/phone-mirror from alfonso-rules/crates/chat-files/src/fits.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.files

/** What a chat takes in one message. The default is for a chat that has said nothing yet. */
data class Limits(
    /** So many photos. */
    val photos: Long,
    /** So many other files. */
    val files: Long,
    /** The bytes of all other files together, if the chat names them. Otherwise each file may have 20 MiB. */
    val filesBytes: Long?,
    /** The bytes of one photo, if the chat names them. A photo is made to fit before it's sent. */
    val photoBytes: Long?,
    /** The longest side of a photo in pixels, if the chat names it. A photo is made to fit before it's sent. */
    val photoSide: Long?,
)
