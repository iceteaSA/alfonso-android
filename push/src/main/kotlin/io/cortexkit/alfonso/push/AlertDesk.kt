package io.cortexkit.alfonso.push

import io.cortexkit.alfonso.bridge.AlertFile
import io.cortexkit.alfonso.bridge.Came
import io.cortexkit.alfonso.bridge.Does
import io.cortexkit.alfonso.bridge.OnDisplay
import io.cortexkit.alfonso.bridge.AlertsAre
import io.cortexkit.alfonso.bridge.alerts.Gone
import io.cortexkit.alfonso.bridge.alerts.Show
import io.cortexkit.alfonso.bridge.alerts.Target
import io.cortexkit.alfonso.bridge.alerts.Tells

/** What the desk needs beside the file and the display. */
internal interface Around {
    /** Goes on while the phone sleeps. */
    fun steady(): Long

    /** Unix milliseconds. */
    fun timeOfDay(): Long
    fun pause(milliseconds: Long)

    /** Whether the person has exactly this on the screen now. */
    fun isSeen(target: Target): Boolean

    /** A line for whoever looks for a mistake. No word of an alert, no id and no ticket. */
    fun note(line: String)
}

/**
 * Does what an alert asks for, one after the other: whoever comes waits until the one before is done. What an alert means is decided in
 * Rust; here it only gets onto the screen.
 *
 * **Something always shows.** Whatever fails on the way, a shorter way is left: without the picture, with the fixed text of its kind, and at
 * last with one text for everything. And only what is on the screen is remembered as shown.
 */
internal class AlertDesk(private val file: AlertFile, private val display: Display, private val key: OpenedKey, private val around: Around) {
    /** When this process has last given a notification to Android. */
    private var lastShown: Long? = null

    /** @return what the core has to hear about it. */
    @Synchronized
    fun arrived(came: Came, language: String = "en"): Tells? {
        val began = around.steady()
        val showing = showing()
        val opened = key.of(file.key())
        val unwrapped = around.steady()
        val says = file.arrived(came, showing.map { it.tag }, opened, around.timeOfDay(), language)
        opened?.fill(0)
        val read = around.steady()
        if (says == null) {
            calmly("the last resort") { display.showSomething() }
            return null
        }
        when (val does = says.does) {
            is Does.Show -> show(does.show, showing)
            is Does.Remove -> calmly("take one away") { display.remove(does.tag) }
            Does.Nothing -> {}
        }
        val shown = around.steady()
        file.done(says.receipt)
        around.note(
            "an alert, in milliseconds: the key ${unwrapped - began}, read ${read - unwrapped}, shown ${shown - read}, " +
                "remembered ${around.steady() - shown}",
        )
        return says.tells
    }

    /** An alert that the app has made itself. The core has looked already whether the person sees its chat. */
    @Synchronized
    fun show(show: Show, receipt: Long) {
        show(show, showing())
        file.done(receipt)
    }

    @Synchronized
    fun takeAway(gone: List<Gone>) {
        val showing = showing()
        for (one in gone) {
            if (showing.any { it.isMeantBy(one) }) calmly("take one away") { display.remove(one.tag) }
        }
    }

    @Synchronized
    fun takeAllAway() {
        calmly("take all away") { display.removeAll() }
        // It belongs to a file that is deleted by now.
        key.forget()
    }

    @Synchronized
    fun look(alerts: () -> AlertsAre?) = OnDisplay(showing().map { it.tag }, calmly("how alerts stand") { alerts() })

    private fun showing() = calmly("what is on the screen") { display.showing() }.orEmpty()

    private fun show(show: Show, showing: List<Showing>) {
        val isThere = showing.any { it.tag == show.tag }
        if (show.target?.let(around::isSeen) == true) {
            // An older one about the same thing has nothing to say any more either.
            if (isThere) calmly("take one away") { display.remove(show.tag) }
            return
        }
        if (isThere) keepTheRate() else makeRoom(showing)
        val endsIn = show.timeout
        calmly("show one") { display.show(show, endsIn) }
            ?: calmly("show one without its picture") { display.show(show.copy(face = null), endsIn) }
            ?: calmly("the last resort") { display.showSomething() }
        lastShown = around.steady()
    }

    /**
     * Android drops a notification that takes the place of another one when the app shows more than five a second, and says so to nobody. For
     * that it keeps a mean time between two of them: 0.7 of the mean before, and 0.3 of the last pause. More than 200 ms are allowed, so a
     * pause of 700 ms is enough by itself, whatever came before.
     */
    private fun keepTheRate() {
        val since = around.steady() - (lastShown ?: return)
        if (since in 0..<AFTER_ANOTHER) around.pause(AFTER_ANOTHER - since)
    }

    private fun makeRoom(showing: List<Showing>) {
        val gone = toMakeRoom(showing).mapTo(HashSet()) { it.tag }
        if (gone.isEmpty()) return
        around.note("${showing.size} notifications are there, so the oldest ones go: ${gone.size}")
        for (tag in gone) calmly("make room") { display.remove(tag) }
        // Android takes them away a moment later, and until then they count.
        repeat(LOOKS) {
            if (showing().none { it.tag in gone }) return
            around.pause(BETWEEN_LOOKS)
        }
    }

    /** What isn't possible is noted by its name. The text of an exception can quote the alert. */
    private inline fun <T : Any> calmly(what: String, call: () -> T?): T? = try {
        call()
    } catch (e: Exception) {
        around.note("$what: ${e.javaClass.name}")
        null
    }

    private companion object {
        const val AFTER_ANOTHER = 700L
        const val LOOKS = 25
        const val BETWEEN_LOOKS = 20L
    }
}
