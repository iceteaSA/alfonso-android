// Made by rust/phone-mirror from alfonso-rules/crates/phone-install/src/changelog.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.install

/**
 * The publisher's own notes about what is new in a package. **Draw them as plain text, below everything that the
 * computer has checked, and say who has written them.**
 */
data class Changelog(
    /** The newest version comes first. A package that would be installed only has the one for its version. */
    val entries: List<ChangelogEntry>,
    /** There can be versions between the installed one and the new one of which these notes say nothing. */
    val earlierAreMissing: Boolean,
)

/** What is new in one version. */
data class ChangelogEntry(
    /** The version. */
    val version: String,
    /** Each is one point of the list. */
    val changes: List<Prose>,
)
