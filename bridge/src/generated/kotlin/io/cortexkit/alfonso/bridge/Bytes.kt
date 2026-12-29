// Made by rust/phone-mirror from rust/phone-bytes/src/phone.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.alerts.Tells

/** What the bridge has to know to open a core, as Kotlin sends it. */
internal data class Opening(
    /** What the core itself has to know. */
    val config: Config,
    /**
     * The folder of `alerts.db`. The core itself never opens that file: it's for the moments in which the app doesn't
     * run.
     */
    val alertsFolder: String,
    /** The way in which the world of the demo is played. Only a build with the demo looks at it. */
    val world: String?,
)

/** One thing for the app, and what the time is. */
internal data class Down(
    /** What the core has given. */
    val next: Next,
    /** By how much the core's time of day is ahead of the phone's. It's zero but for a core that plays the demo. */
    val ahead: Long,
    /** What the core has given in a box that it can't look into itself. */
    val feature: OfFeature?,
)

/** Something that Google has brought, while the core may not even run. */
internal data class Arrived(
    /** What it is. */
    val what: Came,
    /** The tags of this app's notifications that are on the screen. */
    val onScreen: List<String>,
    /** The language of the app's resources, also when the app is not running. */
    val language: String,
)

/**
 * What Google has brought.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Came {
    /** A message: the names and the values of its data, as they are. */
    data class Message(val fields: List<Pair<String, String>>) : Came {
        override fun toString() = "Message(..)"
    }

    /** Only the word that it has thrown away what waited for this phone, because there was too much. */
    data object Dropped : Came
}

/** What to do about it. */
data class AlertSays(
    /** What becomes of the notification. */
    val does: Does,
    /** To be given back when that is done, and only then. 0 when there's nothing to remember. */
    val receipt: Long,
    /** What a core that runs in this process has to hear, whether something shows or not. */
    val tells: Tells?,
)

/**
 * What becomes of a notification.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Does {
    /** Show this one, in the place of the one with the same tag. */
    data class Show(val show: io.cortexkit.alfonso.bridge.alerts.Show) : Does {
        override fun toString() = "Show(..)"
    }

    /** Take the one with this tag away. */
    data class Remove(
        /** The tag. */
        val tag: String,
    ) : Does {
        override fun toString() = "Remove(..)"
    }

    /** Nothing at all. */
    data object Nothing : Does
}
