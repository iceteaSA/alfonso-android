// Made by rust/phone-mirror from alfonso-rules/crates/mail-page/src/facts/draft.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.mailrules

/**
 * Whose mail counts. Without anything in it all new mail does.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Rule(
    /** The senders. One of them is enough. */
    val from: List<Private>,
    /** What the subject contains. */
    val subject: Private?,
) {
    override fun toString() = "Rule(..)"
}

/**
 * A part of the rule.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class Field {
    /** The senders. */
    From,

    /** The subject. */
    Subject,
}

/**
 * Why what was typed can't be a rule.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Invalid {
    /** It isn't one address. */
    data object From : Invalid

    /** Too many senders. */
    data class TooMany(val number: Long) : Invalid {
        override fun toString() = "TooMany(..)"
    }

    /** The subject is too long. */
    data class SubjectTooLong(val number: Long) : Invalid {
        override fun toString() = "SubjectTooLong(..)"
    }
}
