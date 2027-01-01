// Made by rust/phone-mirror from alfonso-rules/crates/chat-files/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.files

import io.cortexkit.alfonso.bridge.outbox.FileId

/**
 * A file in the app's folder.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class File(
    /**
     * Its id. It stays the same when a photo is made smaller. Each owner has a file of its own, also when several have
     * the same bytes.
     */
    val id: FileId,
    /**
     * Its name in the app's folder. Two owners can name the same one, for example when a person sends one photo to
     * several Fonsos: each brings it to its own computer.
     */
    val storedAs: String,
    /** The name that the person knows and that the Fonso gets. */
    val name: String,
    /** Its type, for example `image/jpeg`. */
    val mime: String,
    /** Its bytes. */
    val size: Long,
    /** The SHA-256 of its bytes: 64 hex digits. */
    val sha256: String,
    /** The longest side of a photo in pixels. */
    val longSide: Long?,
) {
    override fun toString() = "File(..)"
}
