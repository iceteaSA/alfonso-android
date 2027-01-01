// Made by rust/phone-mirror from alfonso-rules/crates/mail-page/src/facts/mod.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.mailrules

/**
 * Where a mailbox is read. The order is that of the list to pick from.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class Source {
    /** Gmail, through Service Connections. */
    Gmail,

    /** The program Mail on a Mac, through Browser and Computer Use. */
    AppleMail,
}

/**
 * A computer of the person.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Computer(
    /** The id by which the services name it. */
    val id: String,
    /** What the app calls it. Empty if the app doesn't know it. */
    val name: Private,
    /** What tells it apart from another one with the same name. */
    val mark: String?,
    /** It's the device on which the page stands. Never on a phone. */
    val here: Boolean,
) {
    override fun toString() = "Computer(..)"
}

/**
 * A Fonso.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Fonso(
    /** Its id. */
    val id: String,
    /** Its name. Empty if the app doesn't know it. */
    val name: Private,
) {
    override fun toString() = "Fonso(..)"
}

/**
 * One state of one assignment. Each edit makes a new one.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Revision(
    /** The assignment. */
    val assignmentId: String,
    /** Its revision. It's only compared with others, and a newer one isn't a larger one. */
    val revision: String,
) {
    override fun toString() = "Revision(..)"
}

/**
 * An address at the place where it's read.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Mailbox(
    /** The address. */
    val address: Private,
    /** The kind of source. */
    val source: Source,
    /** The computer that looks into it. */
    val computer: Computer,
) {
    override fun toString() = "Mailbox(..)"
}

/**
 * An address that the Fonso has.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Assignment(
    /** Which one, and which state of it. */
    val key: Revision,
    /** The address. */
    val mailbox: Mailbox,
    /** Whose mail counts. */
    val rule: Rule,
    /** When the computer looked the last time. `null` if it never has, or hasn't answered since the page was opened. */
    val lastChecked: Long?,
    /** It looks less often, because a lot of mail arrives. */
    val checksLessOften: Boolean,
    /** How it stands. `null` as long as nobody has said anything about it, which isn't the same as [Status.Ok]. */
    val state: Status?,
) {
    override fun toString() = "Assignment(..)"
}

/**
 * A time in which nobody looked.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Gap(
    /** By what it's acknowledged. */
    val id: String,
    /** From when until when, if that's known. */
    val span: Pair<Long, Long>?,
) {
    override fun toString() = "Gap(..)"
}

/**
 * Why an account doesn't let Alfonso in.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface SignIn {
    /** The provider wants the person to sign in again. */
    data class Again(
        /** The computer that has this sign-in. */
        val on: Computer,
        /** The sign-in. */
        val credential: Private,
    ) : SignIn {
        override fun toString() = "Again(..)"
    }

    /**
     * The account is gone from CortexKit or, for Apple Mail, from Mail: it was removed there, switched off, or its
     * address stands in two accounts.
     */
    data object Removed : SignIn
}

/**
 * How an address stands.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Status {
    /** Its computer looks into it. */
    data object Ok : Status

    /** Some computer hasn't confirmed the limit yet. */
    data object Pending : Status

    /** Nobody has looked yet. */
    data object Starting : Status

    /** Nobody can say, also for a code that this version doesn't know. */
    data object Unknown : Status

    /** The program Mail is closed. */
    data object MailClosed : Status

    /** The account needs the person. */
    data class SignInNeeded(val signIn: SignIn) : Status {
        override fun toString() = "SignInNeeded(..)"
    }

    /** The provider allows no more for today. */
    data class LimitReached(
        /** When it's tried again. */
        val resumes: Long?,
    ) : Status {
        override fun toString() = "LimitReached(..)"
    }

    /** The source says that its computer can't be reached. */
    data object Unreachable : Status

    /** The computer that looks doesn't answer this app. */
    data object NotAnswering : Status

    /** Mail may have been missed. */
    data class Missed(val gap: Gap) : Status {
        override fun toString() = "Missed(..)"
    }

    /** The Fonso works on another computer now. */
    data class FonsoElsewhere(val computer: Computer) : Status {
        override fun toString() = "FonsoElsewhere(..)"
    }

    /** macOS doesn't let Alfonso read the mail. */
    data class PermissionMissing(val permissionState: PermissionState?) : Status {
        override fun toString() = "PermissionMissing(..)"
    }

    /** Something on the computer needs an update. */
    data object TooOld : Status

    /** The computer's clock is wrong. */
    data object ClockWrong : Status
}

/**
 * How far macOS's question got.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class PermissionState {
    /** Nobody was asked yet. */
    NotRequested,

    /** Somebody has said no. */
    Denied,
}

/**
 * What a computer waits for before it confirms the limit, in the order that gives the person the first useful thing to
 * do.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class WaitingFor {
    /** An update. */
    Update,

    /** It can't be reached. */
    Unreachable,

    /** Nothing that a person could do. */
    Confirmation,
}

/**
 * A computer that hasn't confirmed the limit.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Waiting(
    /** The computer. */
    val computer: Computer,
    /** Why not. */
    val forWhat: WaitingFor,
) {
    override fun toString() = "Waiting(..)"
}

/**
 * The limit of the Fonso's wider mail tools.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Limit(
    /** It holds. */
    val active: Boolean,
    /** Its revision. */
    val revision: String,
    /** Who hasn't confirmed it, each computer once. */
    val waiting: List<Waiting>,
) {
    override fun toString() = "Limit(..)"
}

/**
 * What a source says about one of its addresses.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Availability {
    /** It can be read. */
    data object Available : Availability

    /** It's an account of Gmail, and Gmail has it, too. */
    data object UseGmail : Availability

    /** Two accounts can't be told apart. */
    data class Twice(
        /** What they're called. */
        val accounts: List<Private>,
    ) : Availability {
        override fun toString() = "Twice(..)"
    }

    /** The program Mail is closed. */
    data object MailClosed : Availability

    /** Its name or address can't be read. */
    data object NotReadable : Availability

    /** The source can't be reached. */
    data object Unreachable : Availability

    /** The source needs an update. */
    data object TooOld : Availability

    /** A later version of this source can give the address to a Fonso. */
    data object NotYet : Availability

    /** Anything else, also a reason that this version doesn't know. */
    data object Unknown : Availability
}

/**
 * Why an address can't be taken.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface WhyNot {
    /** This Fonso has it already. */
    data object Has : WhyNot

    /** Gmail has the same one. */
    data object UseGmail : WhyNot

    /** The computer on which the Fonso works has the same account. */
    data class UseHome(val computer: Computer) : WhyNot {
        override fun toString() = "UseHome(..)"
    }

    /** It's only on a computer on which the Fonso doesn't work. */
    data class Elsewhere(
        /** Where the Fonso works. */
        val home: Computer,
    ) : WhyNot {
        override fun toString() = "Elsewhere(..)"
    }

    /** Nobody has said where the Fonso works. */
    data object HomeUnknown : WhyNot

    /** Its source doesn't give it. */
    data class Source(val availability: Availability) : WhyNot {
        override fun toString() = "Source(..)"
    }
}
