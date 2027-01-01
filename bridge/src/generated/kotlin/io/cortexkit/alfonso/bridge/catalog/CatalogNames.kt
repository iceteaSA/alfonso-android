// Made by rust/phone-mirror from alfonso-rules/crates/phone-catalog/src/names.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.catalog

/**
 * What a package is known by: its kind and its exact name. Two packages can have the same title, and one name can stand
 * for two kinds, so nothing else ever finds one.
 *
 * The texts are shared, so a copy costs nothing worth counting.
 */
data class PackageId(
    /** The kind as the registry writes it, such as `memory-profile`. */
    val kind: String,
    /** The name, for example `@cortexkit/flow-board-tidy`. */
    val name: String,
)

/** What kind of thing a package is. */
enum class Kind {
    /** A plugin. */
    Plugin,

    /** A skill. */
    Skill,

    /** A flow. */
    Flow,

    /** A persona. */
    Persona,

    /** A memory pack. */
    MemoryPack,

    /** An ability. */
    Ability,

    /** A kind that this version of the app doesn't know. It stands in the whole list only. */
    Other,
}
