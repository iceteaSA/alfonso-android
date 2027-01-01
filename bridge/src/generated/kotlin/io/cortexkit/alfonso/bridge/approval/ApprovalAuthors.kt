// Made by rust/phone-mirror from alfonso-rules/crates/phone-approval/src/authors.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approval

/**
 * Who changed the file that a setting stands in. That is all the computer knows: it's told about files, not about
 * single settings.
 */
data class ChangedBy(
    /** Everybody whose change was noted, in the computer's order. Empty if it knows only that somebody did. */
    val authors: List<Author>,
    /**
     * **A person, another program or somebody unknown had a part in it, too.** The names alone aren't the whole story
     * then, and a page has to say so.
     */
    val others: Boolean,
)

/** One of those who changed a settings file. */
data class Author(
    /** A Fonso, a worker of one, or a quick session. */
    val who: Who,
    /**
     * The file changed **while a command of theirs ran**, and nobody knows more than that. Never say that they changed
     * it.
     */
    val byCommand: Boolean,
    /** What they wrote about that command. It can say anything, so it's a quotation. */
    val wrote: CardText?,
)

/** What a "no" does to the settings file. */
enum class NoDoes {
    /** The computer puts the approved settings back. */
    PutsBack,

    /**
     * The file belongs to a project, and the computer never writes there: it stays as it is, and its new values have no
     * effect.
     */
    LeavesTheFile,

    /**
     * The computer hasn't said it. The services of CortexKit up to 0.25.60 don't, and most of theirs put the approved
     * settings back. But a program that applies its change only after the answer hasn't written anything yet, and then
     * nothing is put back.
     */
    NotSaid,

    /** Something else, which this version doesn't know. Only that it isn't "put back" is certain. */
    NotKnown,
}
