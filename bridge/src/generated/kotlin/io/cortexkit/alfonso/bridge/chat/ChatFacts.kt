// Made by rust/phone-mirror from rust/phone-chat/src/facts.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.chat

import io.cortexkit.alfonso.bridge.approvalwords.GlanceWords
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** A fleet status, independent of whether the chat itself has answered. */
sealed interface Admission {
    /** The phone recognizes the reason and can explain it in the person's language. */
    data class Explained(
        /** Why the Fonso cannot take a message. */
        val says: Sentence,
        /** What happens next or what the person can do. */
        val help: Sentence,
        /** A page that can help, if any. */
        val opens: AdmissionPage?,
    ) : Admission

    /** A newer reason carries no safe advice or shortcut on this phone. */
    data class Status(
        /** Whether the computer is still trying to get the chat ready. */
        val temporary: Boolean,
    ) : Admission
}

/** A shortcut from the explanation, never a request to change anything. */
sealed interface AdmissionPage {
    /** Folder approvals for the computer that needs one, even when hidden by a dock filter. */
    data class Folders(
        /** The paired computer key, not its name. */
        val computer: String,
    ) : AdmissionPage

    /** The list, not the computer that has been replaced. */
    data object Computers : AdmissionPage
}

/** The few things that the page shows beside its rows. They always come whole. */
data class Facts(
    /** Whose chat it is, and so whether anybody can write in it. */
    val whose: Whose,
    /** How much of the Fonso's work the chat shows. */
    val level: Level,
    /** What there is to see. */
    val shows: Shows,
    /** The service's explanation for a chat refusal, where it has one. */
    val trouble: Trouble?,
    /** The computer is there, but the service that has the chat has been silent for ten seconds. */
    val notAnswering: Boolean,
    /** The computer is still taking in the chat's history, so the newest messages may be missing. */
    val takingIn: Boolean,
    /** The computer can't tell whether the program that runs the chat is still alive. */
    val hostUnknown: Boolean,
    /** Whether the chat goes on above the first row. The rest comes by itself when the person gets near. */
    val above: Edge,
    /**
     * Whether it goes on below the last row. Then the page shows a stretch from further back: `Event::ToEnd` leads to
     * the newest messages.
     */
    val below: Edge,
    /**
     * The Fonso works, or some of its words are still about to appear.
     *
     * Through a short drop of the connection it stays as it was last known. When the computer is silent or away, nobody
     * looks busy.
     */
    val works: Boolean,
    /**
     * The creature beside the message field thinks in a small cloud: the person has just sent something, and nothing of
     * an answer has come yet. It ends by itself with the first row of the answer, and also when nothing comes: when the
     * message stops or is taken back, when it has to wait, when the computer falls silent, and after two minutes.
     *
     * It can be true together with [Facts.works] for a moment, because the first words come later than the work begins.
     */
    val thinks: Boolean,
    /**
     * The last wake could not be confirmed, and the fleet list still shows the person's sleep hold. The screen can
     * offer the same Wake tap as Setup.
     */
    val stillAsleep: Boolean,
    /**
     * The reply that a "Stop" would end. That can also be one that is paused, for example until the person signs in,
     * until there is room under a spending limit, or until an account is free: without a stop, the chat would stand
     * until then. None when there's nothing to stop, when this phone isn't allowed to, in the transcript of a work, and
     * while nobody knows how the Fonso is. [Facts.works] can be true without it: the last words may still be about to
     * appear.
     *
     * A stop names its reply. So one that comes late never ends the next one.
     */
    val stops: Stops?,
    /**
     * The page is as its computer has the chat now: the watch stands, and everything that it owed has come. It's false
     * for a kept copy until then, and while there's no connection.
     *
     * The screen needn't show anything for it. It's for whoever waits for the end of the work: when the page is current
     * and [Facts.works] is false, the Fonso has ended and its newest words are there. Where [Facts.below] says that the
     * chat goes on, this is no word about its end.
     *
     * **It's a word about the newest entries, and not about every row further up.** After a long absence the watch
     * brings only the newest ones. What was kept stands above them as it was, and something can be missing in between,
     * until the reader comes near.
     */
    val isCurrent: Boolean,
    /** What becomes of the message that the page should go to. */
    val looking: Looking,
    /**
     * All Fonsos that are named in the rows of the page, each once: who has written a message or got it, who is
     * mentioned in the words, and who stands in the card of a tool. Each is drawn with its creature. A row that goes
     * takes its Fonso along when no other row names it.
     */
    val fonsos: List<NamedFonso>,
    /** The localized approval headlines that a wake row can refer to by id. */
    val approvals: List<Pair<String, GlanceWords>>,
    /** A reason this Fonso cannot take messages, also visible over existing chat history. */
    val admission: Admission?,
)

/**
 * Whose chat a page shows.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Whose {
    /** The chat of a Fonso, in which the person writes. */
    data object Fonso : Whose

    /**
     * The transcript of a piece of work that a Fonso has given away. **It can only be read:** there's no message field,
     * no search and nothing to stop, and no row of it offers anything to send, to edit or to delete.
     */
    data class Work(
        /** What the work is called, for the head of the page. */
        val title: String,
    ) : Whose {
        override fun toString() = "Work(..)"
    }
}

/** A Fonso that something on a page names. */
data class NamedFonso(
    /** Its id. */
    val id: String,
    /** What it's called. None while nobody has said it. */
    val name: String?,
)

/** A reply that can be stopped, in the words of its computer. */
data class Stops(
    /** The program that the chat runs in. */
    val harness: String,
    /** The chat. */
    val session: String,
    /** The reply. */
    val run: String,
)

/** What there is to see of a chat. */
sealed interface Shows {
    /** Nothing has come yet. */
    data object Nothing : Shows

    /** The chat. */
    data object Chat : Shows

    /** The chat has no message. */
    data object NoMessages : Shows

    /**
     * Nothing new comes at the moment. The rows that are there stay, and the app tries again by itself.
     *
     * In a chat that is open it can also be the program that runs it ([Why.ProgramIsOff]). That is said once it has
     * lasted for ten seconds, so a restart shows nothing, and it's gone as soon as the program is back.
     */
    data class Trouble(val why: Why) : Shows

    /**
     * It can't be read, and trying again changes nothing. The rows that are there stay. It's asked for once more when
     * it's opened anew.
     */
    data class Closed(val why: Why) : Shows
}

/** How it stands with the message that the page should go to: `Event::LookFor` and [Aim.At]. */
enum class Looking {
    /** Nothing is looked for, or it was found. */
    No,

    /**
     * The chat is read around it, and the page stays as it is until then. Or an alert was faster than its message: then
     * the page stands at the chat's end, and goes to the message when it comes.
     */
    Looks,

    /** The message is no longer in the chat. */
    Gone,

    /** It couldn't be read. Asking once more tries it again. */
    Failed,
}
