// Made by rust/phone-mirror from alfonso-rules/crates/phone-install/src/flow.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.install

/** A flow that belongs to a review. */
data class Flow(
    /** Its package. */
    val `package`: String,
    /** The package's version. */
    val version: String,
    /** It's there already and stays as it is. */
    val isPresent: Boolean,
    /** Its title. */
    val title: Prose,
    /** What it's for. */
    val purpose: Prose,
    /** When it runs. */
    val runs: Prose,
    /** The author's account of what it does. */
    val explanation: Prose,
    /** What it can read, one row for each. */
    val canRead: List<String>,
    /** What it can change, one row for each. */
    val canChange: List<String>,
    /** What the person has to know first. */
    val warnings: List<Prose>,
    /**
     * More that it may do: whom it notifies, what it may spend, which sign-ins it uses. The heading and what it says.
     */
    val more: List<Pair<String, String>>,
    /** Its program. */
    val source: Source,
    /** What an update would change. */
    val update: FlowUpdate?,
)

/** The program of a flow. Its text is asked for only when somebody wants to read it. */
data class Source(
    /** Its language, such as `javascript`. */
    val language: String,
    /** How long it is. */
    val bytes: Long,
    /** Its SHA-256. */
    val digest: String,
)

/** What an update of a flow would change. */
data class FlowUpdate(
    /** The number of the version that is there now. Automations counts its versions by itself. */
    val from: Long,
    /** The author's account of what is new. */
    val changes: Prose?,
    /** What is another thing than before. */
    val rows: List<Row>,
    /** Whether it may do more than before. `null` if the computer couldn't compare it. */
    val access: AccessChange?,
)

/** One thing that would be another one. */
data class Row(
    /** What it is. */
    val label: String,
    /** What would happen to it. */
    val change: Changed,
    /** What it is now. */
    val before: String?,
    /** What it would be. */
    val after: String?,
)

/** What would happen to something in an update. */
sealed interface Changed {
    /** It's new. */
    data object Added : io.cortexkit.alfonso.bridge.install.Changed

    /** It goes. */
    data object Removed : io.cortexkit.alfonso.bridge.install.Changed

    /** It would be another one. */
    data object Changed : io.cortexkit.alfonso.bridge.install.Changed

    /** Something that this version doesn't know. */
    data class Other(val word: String) : io.cortexkit.alfonso.bridge.install.Changed
}

/** What a flow may do more than before. */
data class AccessChange(
    /** Each new thing. Empty if it may do nothing more. */
    val more: List<More>,
    /** What it has saved is erased when it runs for the first time after the update. */
    val erasesValues: Boolean,
)
