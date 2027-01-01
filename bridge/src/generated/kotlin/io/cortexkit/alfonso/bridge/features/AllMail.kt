// Made by rust/phone-mirror from rust/phone-all/src/mail.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.FonsoId

/** A visit to Mail. */
data class OpenMail(
    /** Whose mail. */
    val fonso: FonsoId,
    /** The row below the chat, or Mail itself. */
    val place: MailPlace,
)

/** Which part of Mail has a visit. */
enum class MailPlace {
    /** Only the Fonso's row is visible. */
    Row,

    /** The person opened the Mail page. */
    Page,
}
