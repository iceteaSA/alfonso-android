// Made by rust/phone-mirror from alfonso-rules/crates/phone-install/src/reading.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.install

/** Something in a review that takes the yes away. */
data class Flaw(
    /** Where it stands, such as `packages[1].publisher.scope`. It's made of names and never of what stands there. */
    val place: String,
    /** What is wrong with it. */
    val wrong: Wrong,
)

/** What is wrong at a place. */
sealed interface Wrong {
    /** This version doesn't know the member, or the word that stands there where only a few can. A newer one may. */
    data class NotKnown(
        /** The word. `null` for a member. */
        val word: String?,
    ) : Wrong

    /** It isn't there, is there twice, or isn't of the kind that it has to be. */
    data object NotReadable : Wrong

    /** It says something else than another place in the same review. */
    data object Contradicts : Wrong

    /** It gives access or names something, and holds a character that nobody can see. */
    data object Hidden : Wrong
}
