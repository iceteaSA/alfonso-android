// Made by rust/phone-mirror from rust/phone-changes/src/all_read.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.changes

/** All notices of a computer that the person could see were read with one tap. */
data class AllRead(
    /** When the newest notice had changed last, by the computer's clock. It never becomes later by itself. */
    val through: Long,
    /**
     * The unread ones among them, the newest first, 200 at most. Only a computer that is too old for the moment needs
     * them.
     */
    val unread: List<Long>,
    /** How far it is. */
    val how: HowRead,
)

/** How the computer hears that all were read. */
sealed interface HowRead {
    /** With the moment. Every tap begins with this. */
    data object AtOnce : HowRead

    /**
     * The same, after so many calls to which nobody has answered. The page reads the list, and says [HowRead.Listed]
     * then.
     */
    data class Unanswered(val number: Long) : HowRead

    /**
     * The computer is too old for the moment. Nothing goes until the page says [HowRead.OneByOne], with those that are
     * still as the person saw them.
     */
    data object NeedsNumbers : HowRead

    /** The computer hears one number after the other. */
    data object OneByOne : HowRead

    /** The list says how it is, so the computer needn't hear anything any more. It's never owed: it ends what was. */
    data object Listed : HowRead
}
