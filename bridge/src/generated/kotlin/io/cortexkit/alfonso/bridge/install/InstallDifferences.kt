// Made by rust/phone-mirror from alfonso-rules/crates/phone-install/src/differences.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.install

/** A package that isn't the same in two reviews. */
data class Difference(
    /** Its name. */
    val `package`: String,
    /** What is different, in the order in which it matters. */
    val aspects: List<Aspect>,
)

/** Something that can be different about a package. */
enum class Aspect {
    /** The package is only in one of the two, something else would happen to it, or something else brings it along. */
    Package,

    /** Its version, or the one that is there now. */
    Version,

    /** Who has published it. */
    Publisher,

    /** What it may read, change, reach or ask for, and who keeps their access. */
    Access,

    /** What the person has to know first. */
    Warnings,

    /** Its files or its program. */
    Files,

    /** The skills within it. */
    Skills,

    /** The sign-ins that it needs. */
    SignIns,

    /** What there is to choose. */
    Choices,

    /** Who uses it. */
    UsedBy,

    /** Whether it could be checked. */
    Checks,

    /** Its title, and what its author says about it. */
    Words,
}
