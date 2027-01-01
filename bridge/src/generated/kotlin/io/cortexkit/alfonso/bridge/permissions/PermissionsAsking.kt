// Made by rust/phone-mirror from alfonso-rules/crates/phone-permissions/src/asking.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.permissions

/**
 * Where the question stands that comes before a permission or a refusal is removed.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Asking {
    /** The lists are being read, because only what was read a moment ago can be removed. */
    data object Reading : Asking

    /** The person can answer. */
    data class Ask(val question: Question) : Asking {
        override fun toString() = "Ask(..)"
    }

    /** The person can sign. */
    data class Sign(val sheet: Sheet) : Asking {
        override fun toString() = "Sign(..)"
    }

    /**
     * Nothing of what they wanted to sign can be signed now, and this is why for each row. It's empty if nothing waits
     * any more. If a module doesn't answer, or a refusal isn't signed yet, `again` can help.
     */
    data class NothingLeft(val list: List<LeftOut>) : Asking {
        override fun toString() = "NothingLeft(..)"
    }

    /** This version of the app can't sign that. It can be done on a computer. */
    data class CantSign(
        /** The computer that has prepared it, or hasn't. */
        val computer: ComputerName,
    ) : Asking {
        override fun toString() = "CantSign(..)"
    }

    /** The row is gone already. */
    data object Over : Asking

    /**
     * Only after `press_id`: the list that was just read has no row with this id. Whoever has named it has to read its
     * own list again.
     */
    data object NotHere : Asking

    /** Only after `press_id` and for what needs a signature: the computer doesn't answer. `again` asks it once more. */
    data class NoAnswer(
        /** The computer. */
        val computer: ComputerName,
    ) : Asking {
        override fun toString() = "NoAnswer(..)"
    }

    /**
     * Only after `press_id` and for what needs a signature: the computer doesn't show its permissions to this phone.
     */
    data class NotAllowed(
        /** The computer. */
        val computer: ComputerName,
    ) : Asking {
        override fun toString() = "NotAllowed(..)"
    }

    /** The computer can't say whether the row is still there. */
    data class CantRead(
        /** The computer. */
        val computer: ComputerName,
        /** The module that couldn't be read. */
        val module: Module,
    ) : Asking {
        override fun toString() = "CantRead(..)"
    }
}

/**
 * Which question an answer is for. A question whose words change becomes another one.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class QuestionId(val number: Long) {
    override fun toString() = "QuestionId(..)"
}

/**
 * What a yes to a question does.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class Change {
    /** It ends a permission. Less is allowed then. */
    Revoke,

    /**
     * It takes a refusal away. **More is allowed then,** and the computer asks the person who they are before it does
     * it.
     */
    AllowAgain,
}

/**
 * The question before a permission or a refusal is removed.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Question(
    /** For `Permissions::confirm`. */
    val id: QuestionId,
    /** What a yes does. */
    val change: Change,
    /** The row that it's about. */
    val row: RowKey,
    /** Who holds it. */
    val holder: HolderKey,
    /** As in [HolderRow.name]. */
    val holderName: String?,
    /** As in [HolderRow.needsId]. */
    val needsId: Boolean,
    /** As in [Row.heldBy]. */
    val heldBy: TheirWords?,
    /** What it covers. Of a refusal, what it forbids. */
    val subject: TheirWords,
    /** The computer's own sentence about it. */
    val sentence: TheirWords?,
    /** As in [OtherRow.namesActions], for the [Question.sentence]. */
    val namesActions: Boolean,
    /**
     * The same texts in the language of the app, as the row has them. Show each of them in place of the computer's own
     * text, which stays for the others.
     */
    val read: PermissionText?,
    /** For a rule about mail, whom it's about. */
    val mail: Mail?,
    /** What the module says about the time afterwards, to be shown word for word. */
    val removalNote: TheirWords?,
    /**
     * The Fonso will ask the next time. For a service, a program or an automation nobody does. It isn't said either
     * when it wouldn't be true: when a refusal stays in force, or when an earlier permission counts again.
     */
    val asksAgain: Boolean,
    /**
     * The permissions that this refusal keeps from counting: by holder, and there the broad ones first and then by
     * name. They count again without it, unless another refusal covers them, too: a computer names only one for each.
     */
    val countsAgain: List<OtherRow>,
    /** What can be chosen. The first one is chosen at first. */
    val choices: List<Choice>,
    /**
     * The active fleet members, including unpaired computers, targeted by a single [Choice.Everywhere] call. Empty for
     * questions without a single fleet call.
     */
    val fleetTargets: List<WhichComputer>,
    /** Computers of the row that don't answer. They cannot be contacted directly. */
    val silent: List<ComputerName>,
    /** As in [Row.elsewhere]. */
    val elsewhere: List<Elsewhere>,
) {
    override fun toString() = "Question(..)"
}

/**
 * Where a row is to be removed.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Choice {
    /**
     * On all computers that have it. The shared grant may offer one request for them all; otherwise each computer must
     * be reachable, or the removal may be asked for again from a row in [Kept.Failed].
     */
    data object Everywhere : Choice

    /**
     * On each computer where it can be removed now. It's offered in place of [Choice.Everywhere] while it stays in
     * force on another one: on one that is [Question.silent], or [Question.elsewhere].
     */
    data class These(
        /** These are at least two, in the order of the row. */
        val computers: List<ComputerName>,
    ) : Choice {
        override fun toString() = "These(..)"
    }

    /** Only on this one. */
    data class Only(val computer: ComputerName) : Choice {
        override fun toString() = "Only(..)"
    }
}
