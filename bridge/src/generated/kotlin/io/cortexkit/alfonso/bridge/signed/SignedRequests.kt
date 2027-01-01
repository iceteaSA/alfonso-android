// Made by rust/phone-mirror from alfonso-rules/crates/phone-signed/src/requests.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.signed

/** What a Fonso asks for. */
data class SecretUse(
    /** One or more, in the card's order. Never shortened. */
    val requests: List<Request>,
)

/** One request of a card. */
data class Request(
    /** The vault's id for it. `SignedCard::switched` takes it. `null` if the card gives none. */
    val id: String?,
    /** What it asks for. `null` if that can't be read. */
    val says: Use?,
    /** Why this one can't be allowed. The others still can. */
    val onlyNo: OnlyNo?,
)

/** What one request asks for. All of it is signed, except names. */
data class Use(
    /** What is used, and for what. */
    val wants: Wants,
    /**
     * A yes to this request also presses the sign-in button. Show "Sign in with this login" instead of "Use this
     * secret". The Fonso never sees the password. The computer types it into the sign-in form and presses the sign-in
     * button.
     */
    val signsIn: Boolean,
    /** Who asks. */
    val asks: Asker,
    /** A yes also covers every worker of the Fonso, those of tomorrow included. */
    val workers: Boolean,
    /** The vault that asks, and where a yes counts. */
    val vault: Vault,
    /** The computer that the request came from, if it isn't the vault's own: `fed-computer:` and 32 digits. */
    val askedFrom: String?,
    /** How long it may last, in the order of the contract. The narrowest comes first. */
    val lengths: List<Lasts>,
    /** When the request ends, by the clock of the vault's computer. */
    val endsAtMs: Long,
)

/** A vault. */
data class Vault(
    /**
     * Its signed id: `fed-computer:` and the first 32 hex digits of the SHA-256 of its computer's public key. **This
     * isn't a machine id.** The caller can work it out for each computer that this phone is paired with, and its own
     * name for that computer is better than the one below.
     */
    val id: String,
    /** What the card calls its computer. It isn't signed. `null` if the card has no name for it. */
    val name: String?,
)

/** Who asks for something. */
data class Asker(
    /** The Fonso. `null` if the vault doesn't know one: a program asks, or a worker of nobody in particular. */
    val fonso: Named?,
    /** Which part of it. */
    val part: Part,
    /** The module that runs the chat. */
    val chatOwner: String,
    /** The chat, in that module's own words. They aren't meant for people. */
    val chat: String,
    /** Which life of that chat. */
    val chatEpoch: Long,
)

/** Which part of a Fonso asks. */
sealed interface Part {
    /** The Fonso itself. */
    data object Itself : Part

    /** One of its workers. A yes covers only this one, unless [Use.workers] is set. */
    data object Worker : Part

    /** Something else, in the computer's word. */
    data class Other(val word: String) : Part
}

/** What is used, and for what. */
sealed interface Wants {
    /** A saved key or login. */
    data class Secret(
        /** The name that the person gave it. */
        val name: String,
        /** Which saved version of it. */
        val secretVersion: String,
        /** Everywhere it may be sent to. */
        val goesTo: Destination,
    ) : Wants

    /** The password for `sudo`, for one command. */
    data class Sudo(
        /** The name of the saved password. */
        val name: String,
        /** Which saved version of it. */
        val secretVersion: String,
        /** The account that the command runs as. */
        val user: String,
        /** The command. */
        val command: String,
        /** The folder that it runs in. */
        val folder: String,
        /** Why, in the Fonso's own words. */
        val purpose: String,
        /** What the Fonso expects to happen, in its own words. It may be empty. */
        val expects: String,
        /** Whether it can be undone, by the Fonso's own word. */
        val undoable: Undoable,
    ) : Wants

    /** A program would read the saved password itself. These are display facts, not a command line. */
    data class Program(
        /** The name of the password, never its value. */
        val name: String,
        /** The version of the saved password. */
        val secretVersion: String,
        /** The program name taken from the requested path. */
        val program: String,
        /** The full path as requested. */
        val path: String,
        /** The resolved file when different from the requested path. */
        val file: String?,
        /** One finished line per argument. No arguments and one empty argument are different. */
        val argumentLines: List<String>,
        /** The folder where the program would run. */
        val folder: String,
        /** The Fonso's own explanation. */
        val purpose: String,
        /** The result the Fonso expects, if given. */
        val expects: String,
        /** Whether the Fonso says this can be undone. */
        val undoable: Undoable,
    ) : Wants

    /** A login on another computer over SSH, signed with a saved key. */
    data class Ssh(
        /** The vault's id of the key. */
        val key: String,
        /** Which saved version of it. */
        val keyVersion: String,
        /** The fingerprint of its public half, as SSH shows it. */
        val fingerprint: String,
        /** The account there. */
        val user: String,
        /** The other computer. */
        val host: String,
        /** The port there. */
        val port: Long,
        /** The command that needs it. */
        val command: String,
        /** The folder that it runs in. */
        val folder: String,
    ) : Wants
}
