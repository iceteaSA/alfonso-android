// Made by rust/phone-mirror from alfonso-rules/crates/chat-outbox/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.outbox

/** A command of the person. */
enum class Command {
    /** `Event::Send`. */
    Send,

    /** `Event::TakeIn`. */
    TakeIn,

    /** `Event::TryNow`. */
    TryNow,

    /** `Event::SendAgain`. */
    SendAgain,

    /** `Event::Edit`. */
    Edit,

    /** `Event::Delete`. */
    Delete,

    /** `Event::Agree`. */
    Agree,
}
