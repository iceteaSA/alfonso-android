// Made by rust/phone-mirror from rust/phone-changes/src/owed.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.changes

import io.cortexkit.alfonso.bridge.PersonIs

/** Something that is owed to a computer. */
sealed interface Owed {
    /** The person has read a notice. */
    data class NoticeRead(
        /** The notice. */
        val notice: Long,
    ) : Owed

    /** The person has read every notice of this computer that they could see, with one tap. */
    data class NoticesRead(val allRead: AllRead) : Owed

    /** The person has put a notice away. */
    data class NoticeDismissed(
        /** The notice. */
        val notice: Long,
    ) : Owed

    /** The person doesn't want to see notices like this one for a while. */
    data class NoticeMuted(
        /** The notice. */
        val notice: Long,
        /** Which ones are like it. */
        val scope: MuteScope,
        /** For how long. */
        val time: MuteTime,
    ) : Owed

    /** The person has read a room. */
    data class RoomRead(
        /** The room. */
        val room: String,
        /** The number of the last event that they have read. */
        val through: Long,
    ) : Owed

    /**
     * The person has seen that a room has refused their post, and has settled it. The room lists it until it hears
     * this.
     */
    data class PostSettled(
        /** The room. */
        val room: String,
        /** The id under which the post was sent. */
        val post: String,
    ) : Owed

    /**
     * A vault has granted what this card asks for, and the card has to hear the person's yes, so that the Fonso goes
     * on.
     *
     * It comes from a `VaultYes` and is never given with an `Event::Owe`. `Changes::owed` leaves it out, because the
     * page of the card has its `VaultState`.
     */
    data class CardAllowed(
        /** The card's id. */
        val card: String,
        /** Which filing of it was answered. */
        val round: Long,
        /** The number of the person's command. After a start it's told by it whether the same one is given again. */
        val command: Long,
        /** The parameters of the answer, as a finished text. */
        val answer: CardAnswer,
        /** When the request ends, in Unix milliseconds. */
        val until: Long,
        /** The requests that the vault has refused. */
        val leftOut: List<NotGranted>,
    ) : Owed

    /**
     * The phone has these keys of the computer and can open alerts that were signed with them.
     *
     * Name exactly what `phone-alerts` has read back from its file. With an empty list, or with a `seal_key` that isn't
     * a key, or with the secret of a key that isn't named, nothing is sent, and what was owed before stays. No page
     * shows it, so `Changes::owed` leaves it out, and its end is an `Action::KeysHeard`.
     */
    data class SenderKeys(
        /** Their short ids. They take the place of all that were acknowledged before. */
        val ids: List<String>,
        /**
         * The public half of the phone's own key, if this computer takes it from the phone. It seals with that one from
         * then on.
         */
        val sealKey: String?,
        /**
         * The ids of the secrets that the phone can use, for a computer that seals with one: the id of a key, and that
         * of its secret. An id says nothing about the secret.
         */
        val secretIds: List<Pair<String, String>>,
    ) : Owed

    /**
     * Where the person is now, so that the computer knows whether to alert the phone.
     *
     * Name it only to a computer that has a session; without one, nothing happens. The newest takes the place of one
     * that hasn't gone yet, and there's never a second one under way to the same computer. **Each is sent once.** Its
     * end is an `Action::HereHeard`. No page shows it, so `Changes::owed` leaves it out.
     */
    data class Here(
        /** Where they are. */
        val person: PersonIs,
    ) : Owed
}

/**
 * The parameters of the answer to a card, as a finished text. `Debug` only says how long it is, because it holds what
 * the person has signed.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class CardAnswer(val text: String) {
    override fun toString() = "CardAnswer(..)"
}

/** Which notices are muted with one. */
enum class MuteScope {
    /** All of its sender. */
    Sender,

    /** All of its kind. */
    Kind,
}

/** For how long notices are muted. */
enum class MuteTime {
    /** A day. */
    Day,

    /** Seven days. */
    Week,

    /** Until the person takes it back. */
    Forever,
}
