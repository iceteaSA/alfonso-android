// Made by rust/phone-mirror from alfonso-rules/crates/phone-catalog/src/list.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.catalog

/** Which packages the person wants to see. */
enum class Filter {
    /** All, also those of a kind that this version of the app doesn't know. */
    All,

    /** Plugins. */
    Plugins,

    /** Skills. */
    Skills,

    /** Flows. */
    Flows,

    /** Personas. */
    Personas,

    /** Memory packs. */
    MemoryPacks,

    /** Abilities. */
    Abilities,
}

/**
 * What the person sees of the list. It's kept while they look at a package, so that they come back to the same place.
 */
data class View(
    /** The filter. */
    val filter: Filter,
    /**
     * The search. A package is found if each word stands somewhere in its title, its name, its publisher or its
     * summary. Capitals and accents don't matter.
     */
    val search: String,
    /** The package at the top of the screen. `null` at the beginning of the list, and after a new search or filter. */
    val top: PackageId?,
)
