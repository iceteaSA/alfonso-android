// Made by rust/phone-mirror from alfonso-rules/crates/chat-facts/src/opens.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.chat

/** The destination, even if the window has to show the card's own words instead. */
sealed interface ArrivalOpens {
    data class Conversation(val from: String, val to: String, val message: String) : ArrivalOpens

    /**
     * A message the chat's own Alfonso sent: the same conversation as a message it received opens. `to` is the
     * recipient's name; the card's recipient also carries its id where the chat knows it, and the window finds the
     * Alfonso by that id first when the card is pressed. `message` is the sent message's id when the send's reply or
     * its record named one; without it the conversation opens at its newest message.
     */
    data class Sent(val to: String?, val message: String?) : ArrivalOpens
    data class Room(val room: String, val seq: Long) : ArrivalOpens
    data class Work(val item: String?, val task: String?) : ArrivalOpens
    data class Sidekick(val id: String) : ArrivalOpens
    data class Command(val task: String) : ArrivalOpens
    data class Ask(val id: String) : ArrivalOpens
    data class Approval(val id: String) : ArrivalOpens
    data object Words : ArrivalOpens
}
