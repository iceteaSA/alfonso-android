// Made by rust/phone-mirror from alfonso-rules/crates/phone-install/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.install

/**
 * A text of its own page, from `Action::ShowText` as long as the page names it. The number means nothing: a screen only
 * compares it.
 */
@JvmInline
value class TextId(val number: Long)

/** What the person tapped. */
data class Asked(
    /**
     * The computer that makes the review. For an approval it's the one that needs it, and else one that answers now.
     */
    val computer: String,
    /** What to do. */
    val what: What,
    /** The sort of the package. */
    val kind: PackageKind,
    /** Its name. */
    val name: String,
    /** The version that was on the screen. For a skill from GitHub it's the commit. */
    val version: String,
    /** Only for a skill from GitHub: the SHA-256 of what is there at that commit, as the computer has offered it. */
    val content: String?,
    /** The title that was on the screen. It's only shown, and nothing is found by it. */
    val title: String?,
)

/** What the person wants to do with a package. */
sealed interface What {
    /** Install it on all computers. */
    data object Add : What

    /** Put another version in the place of the one that is installed, on all computers. */
    data class Update(
        /**
         * The version that was on the screen as installed. If the review is about another one, there's no yes to it.
         */
        val from: String?,
    ) : What

    /** Let this one computer run it. */
    data object ApproveHere : What
}

/** How a package stands on one computer. */
sealed interface Here {
    /** "Ready to use." */
    data object Ready : Here

    /** "Not ready yet." It waits for these modules. */
    data class Waiting(
        /** What they are called. */
        val modules: List<String>,
    ) : Here

    /** Somebody has to approve it for this computer. */
    data object NeedsApproval : Here

    /** It can't run there. */
    data object NotAvailable : Here

    /** The computer hasn't said it, or not since the installation. */
    data object NotKnown : Here

    /** There's no session with the computer. */
    data object Offline : Here
}
