// Made by rust/phone-mirror from alfonso-rules/crates/phone-install/src/choices.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.install

/** One list of things to choose from. */
data class Choices(
    /** Names the list in taps and in the request. */
    val key: String,
    /** Its heading. */
    val label: String,
    /** One quiet line below the heading. */
    val note: Prose?,
    /** The packages that it's for, by name and version. **The one answer counts for each of them.** */
    val packages: List<Pair<String, String>>,
    /** What is chosen here. */
    val kind: ChoiceKind,
    /** At least so many have to be chosen. */
    val least: Long,
    /** At most so many can be. */
    val most: Long,
    /** The things. */
    val options: List<Choice>,
)

/** What is chosen in a list. */
sealed interface ChoiceKind {
    /** Something that an ability gives, such as calendars. */
    data class Ability(
        /** The module that gives it. */
        val module: String,
    ) : ChoiceKind

    /** Where something goes. */
    data object Destination : ChoiceKind

    /** The Fonsos that may use a plugin. */
    data object Fonsos : ChoiceKind

    /** Something that this version doesn't know. */
    data class Other(val word: String) : ChoiceKind
}

/** One thing that can be chosen. */
data class Choice(
    /** Names it in taps and in the request. */
    val id: String,
    /** What the person reads. */
    val label: String,
    /** Another thing in this list reads the same. Then the id has to stand beside the label. */
    val needsItsId: Boolean,
)
